use std::io::{Cursor, Read, Write};
use std::path::Path;

use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::models::{
    BahanAjar, Cpl, Cpmk, MataKuliah, ModulAjar, ProdiProfile, RpsDocument, RpsMinggu, RpsPenilaian, RpsRubrik,
    RpsTemplate, SubCpmk,
};

const FALLBACK_RPS_LAMA: &[u8] =
    include_bytes!("../../resources/bahan/rps-ganjil/RPS OBE Sistem Operasi Jaringan.docx");
const FALLBACK_RPS_BARU: &[u8] = include_bytes!("../../resources/bahan/rps-genap/RPS_Multimedia_Revisi.docx");

#[derive(Clone, Debug)]
pub struct SignatureAsset {
    pub bytes: Vec<u8>,
    pub ext: String,
}

#[derive(Clone, Debug, Default)]
pub struct RpsSignatures {
    pub penyusun_rps: Option<SignatureAsset>,
    pub koordinator_mk: Option<SignatureAsset>,
    pub dosen_pengampu: Option<SignatureAsset>,
    pub dosen_pengampu_2: Option<SignatureAsset>,
    pub koordinator_prodi: Option<SignatureAsset>,
}

pub struct RpsExportData<'a> {
    pub prodi: &'a ProdiProfile,
    pub mk: &'a MataKuliah,
    pub template: &'a RpsTemplate,
    pub rps: &'a RpsDocument,
    pub cpls: &'a [Cpl],
    pub cpmks: &'a [Cpmk],
    pub sub_cpmks: &'a [SubCpmk],
    pub minggus: &'a [RpsMinggu],
    pub penilaians: &'a [RpsPenilaian],
    pub rubriks: &'a [RpsRubrik],
    pub signatures: RpsSignatures,
}

/// Exports an RPS by patching the actual `.docx` template file in-place so all logos, styles,
/// borders, column widths, signatures, and table layouts match the template cleanly.
pub fn export_rps_docx(data: &RpsExportData<'_>) -> Result<Vec<u8>, String> {
    let template_bytes = load_template_bytes(data.template)?;
    let mut in_zip =
        ZipArchive::new(Cursor::new(&template_bytes)).map_err(|e| format!("Gagal membuka template DOCX: {e}"))?;

    let mut out_buf = Cursor::new(Vec::new());
    let mut out_zip = ZipWriter::new(&mut out_buf);

    let extra_signatures = collect_signature_entries(&data.signatures);

    for idx in 0..in_zip.len() {
        let mut file = in_zip.by_index(idx).map_err(|e| e.to_string())?;
        let name = file.name().map_err(|e| e.to_string())?.to_string();

        if file.is_dir() {
            out_zip
                .add_directory(&name, SimpleFileOptions::default())
                .map_err(|e| e.to_string())?;
            continue;
        }

        let mut content = Vec::new();
        file.read_to_end(&mut content).map_err(|e| e.to_string())?;

        let final_bytes = if name == "word/document.xml" {
            let xml = String::from_utf8_lossy(&content);
            patch_document_xml(&xml, data).into_bytes()
        } else if name == "word/_rels/document.xml.rels" && !extra_signatures.is_empty() {
            let rels_xml = String::from_utf8_lossy(&content);
            inject_signature_rels(&rels_xml, &extra_signatures).into_bytes()
        } else if name == "[Content_Types].xml" && !extra_signatures.is_empty() {
            let ct_xml = String::from_utf8_lossy(&content);
            ensure_image_content_types(&ct_xml).into_bytes()
        } else {
            content
        };

        out_zip
            .start_file(&name, SimpleFileOptions::default())
            .map_err(|e| e.to_string())?;
        out_zip.write_all(&final_bytes).map_err(|e| e.to_string())?;
    }

    for (_, zip_path, bytes) in extra_signatures {
        out_zip
            .start_file(&zip_path, SimpleFileOptions::default())
            .map_err(|e| e.to_string())?;
        out_zip.write_all(&bytes).map_err(|e| e.to_string())?;
    }

    out_zip.finish().map_err(|e| e.to_string())?;
    Ok(out_buf.into_inner())
}

fn collect_signature_entries(sigs: &RpsSignatures) -> Vec<(&'static str, String, Vec<u8>)> {
    let mut entries = Vec::new();
    for (rid, base, asset_opt) in [
        ("rIdTtdPenyusun", "ttd_penyusun", sigs.penyusun_rps.as_ref()),
        ("rIdTtdKoorMk", "ttd_koor_mk", sigs.koordinator_mk.as_ref()),
        ("rIdTtdDosen", "ttd_dosen", sigs.dosen_pengampu.as_ref()),
        ("rIdTtdDosen2", "ttd_dosen_2", sigs.dosen_pengampu_2.as_ref()),
        ("rIdTtdKaprodi", "ttd_kaprodi", sigs.koordinator_prodi.as_ref()),
    ] {
        if let Some(asset) = asset_opt {
            let ext = match asset.ext.to_lowercase().as_str() {
                "jpg" | "jpeg" => "jpg",
                "webp" => "webp",
                _ => "png",
            };
            entries.push((rid, format!("word/media/{base}.{ext}"), asset.bytes.clone()));
        }
    }
    entries
}

fn inject_signature_rels(xml: &str, entries: &[(&'static str, String, Vec<u8>)]) -> String {
    let mut extra = String::new();
    for (rid, zip_path, _) in entries {
        let target = zip_path.strip_prefix("word/").unwrap_or(zip_path);
        if !xml.contains(rid) {
            extra.push_str(&format!(
                "<Relationship Id=\"{rid}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"{target}\"/>"
            ));
        }
    }
    if extra.is_empty() {
        return xml.to_string();
    }
    xml.replace("</Relationships>", &format!("{extra}</Relationships>"))
}

fn ensure_image_content_types(xml: &str) -> String {
    let mut extra = String::new();
    for (ext, mime) in [
        ("png", "image/png"),
        ("jpg", "image/jpeg"),
        ("jpeg", "image/jpeg"),
        ("webp", "image/webp"),
    ] {
        if !xml.contains(&format!("Extension=\"{ext}\"")) {
            extra.push_str(&format!("<Default Extension=\"{ext}\" ContentType=\"{mime}\"/>"));
        }
    }
    if extra.is_empty() {
        return xml.to_string();
    }
    xml.replace("</Types>", &format!("{extra}</Types>"))
}

fn load_template_bytes(template: &RpsTemplate) -> Result<Vec<u8>, String> {
    if let Some(ref rel_path) = template.file_path {
        let direct = Path::new(rel_path);
        if direct.is_file() {
            return std::fs::read(direct).map_err(|e| e.to_string());
        }
        let storage_private = Path::new("storage/app/private").join(rel_path);
        if storage_private.is_file() {
            return std::fs::read(storage_private).map_err(|e| e.to_string());
        }
        let storage_app = Path::new("storage/app").join(rel_path);
        if storage_app.is_file() {
            return std::fs::read(storage_app).map_err(|e| e.to_string());
        }
    }

    let mode = template
        .schema_json
        .get("evaluation_mode")
        .and_then(|v| v.as_str())
        .unwrap_or("formatif_sumatif");

    if template.kode == "rps_lama" || mode == "pjbl_komponen" {
        Ok(FALLBACK_RPS_LAMA.to_vec())
    } else {
        Ok(FALLBACK_RPS_BARU.to_vec())
    }
}

fn patch_document_xml(xml: &str, data: &RpsExportData<'_>) -> String {
    let Some((body_start, body_end)) = find_outer_tag_content(xml, "w:body") else {
        return xml.to_string();
    };

    let prefix = &xml[..body_start];
    let body = &xml[body_start..body_end];
    let suffix = &xml[body_end..];

    let segments = split_top_level_blocks(body);
    let mut out_body = String::with_capacity(body.len() + 8192);
    let mut table_idx = 0usize;
    let mut rubrik_heading_ctx = String::new();

    let mut prev_para_lower = String::new();
    let has_praktikum_rubrik = data.rubriks.iter().any(|r| r.tipe.ends_with("_praktikum"));
    let mut skip_praktikum_section = false;

    for seg in segments {
        if seg.starts_with("<w:tbl") {
            if skip_praktikum_section {
                table_idx += 1;
                continue;
            }
            let patched = patch_table(&seg, table_idx, &rubrik_heading_ctx, data);
            out_body.push_str(&patched);
            table_idx += 1;
        } else if seg.starts_with("<w:p") {
            let p_text = extract_all_text(&seg);
            let lower = p_text.to_lowercase();
            if (lower == "praktikum"
                || lower.contains("penilaian kerja")
                || lower.contains("penilaian laporan")
                || lower.contains("penilaian ujian praktikum"))
                && !has_praktikum_rubrik
            {
                skip_praktikum_section = true;
                continue;
            }
            if lower.contains("penilaian tugas") {
                skip_praktikum_section = false;
                rubrik_heading_ctx = "tugas".into();
            } else if lower.contains("penilaian uts") {
                skip_praktikum_section = false;
                rubrik_heading_ctx = "uts".into();
            } else if lower.contains("penilaian uas") {
                skip_praktikum_section = false;
                rubrik_heading_ctx = "uas".into();
            } else if lower.contains("penilaian sikap") {
                skip_praktikum_section = false;
                rubrik_heading_ctx = "sikap".into();
            } else if lower.contains("penilaian kerja") {
                rubrik_heading_ctx = "kerja_praktikum".into();
            } else if lower.contains("penilaian laporan") {
                rubrik_heading_ctx = "laporan_praktikum".into();
            } else if lower.contains("penilaian ujian praktikum") {
                rubrik_heading_ctx = "ujian_praktikum".into();
            }
            if skip_praktikum_section {
                continue;
            }
            let patched_p = if seg.contains("<w:txbxContent>") {
                patch_txbx_contents_in_segment(&seg, data)
            } else {
                patch_cover_paragraph(&seg, &p_text, &prev_para_lower, data)
            };
            prev_para_lower = lower;
            out_body.push_str(&patched_p);
        } else {
            out_body.push_str(&seg);
        }
    }

    format!("{prefix}{out_body}{suffix}")
}

fn cover_year_and_penyusun<'a>(data: &'a RpsExportData<'a>) -> (&'a str, &'a str) {
    let year = data
        .rps
        .tahun_cover
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            data.rps
                .tanggal_pengesahan
                .as_deref()
                .and_then(|s| s.split_whitespace().last())
                .filter(|w| w.len() == 4 && w.chars().all(|c| c.is_ascii_digit()))
        })
        .unwrap_or("2026");

    let penyusun = data
        .rps
        .penyusun_rps
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .or(data.rps.dosen_pengampu.as_deref())
        .unwrap_or("-");

    (year, penyusun)
}

fn format_multiline_names(raw: &str) -> String {
    let parts: Vec<&str> = raw
        .split([';', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        "-".to_string()
    } else {
        parts.join("\n")
    }
}

fn format_numbered_names(raw: &str) -> String {
    let parts: Vec<&str> = raw
        .split([';', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    match parts.len() {
        0 => "-".to_string(),
        1 => parts[0].to_string(),
        _ => parts
            .iter()
            .enumerate()
            .map(|(i, p)| format!("{}) {p}", i + 1))
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn patch_txbx_contents_in_segment(seg: &str, data: &RpsExportData<'_>) -> String {
    let mut out = String::with_capacity(seg.len());
    let mut pos = 0usize;
    while pos < seg.len() {
        if let Some(rel) = seg[pos..].find("<w:txbxContent>") {
            let abs_start = pos + rel;
            out.push_str(&seg[pos..abs_start]);
            if let Some(abs_end) = find_balanced_element_end(seg, abs_start, "w:txbxContent") {
                out.push_str(&patch_single_txbx_content(&seg[abs_start..abs_end], data));
                pos = abs_end;
                continue;
            }
        }
        out.push_str(&seg[pos..]);
        break;
    }
    out
}

fn patch_single_txbx_content(txbx: &str, data: &RpsExportData<'_>) -> String {
    let Some(open_end) = txbx.find('>').map(|i| i + 1) else {
        return txbx.to_string();
    };
    let Some(close_start) = txbx.rfind("</w:txbxContent>") else {
        return txbx.to_string();
    };

    let (year, penyusun) = cover_year_and_penyusun(data);
    let penyusun_multi = format_multiline_names(penyusun);
    let prodi_short = data
        .prodi
        .nama
        .to_uppercase()
        .strip_prefix("PROGRAM STUDI ")
        .map(str::to_string)
        .unwrap_or_else(|| data.prodi.nama.to_uppercase());

    let inner = &txbx[open_end..close_start];
    let mut out_inner = String::with_capacity(inner.len());
    let mut pos = 0usize;
    let mut clear_remaining_penyusun = false;

    while pos < inner.len() {
        if let Some(rel) = find_next_open_tag(&inner[pos..], "w:p") {
            let p_start = pos + rel;
            out_inner.push_str(&inner[pos..p_start]);
            if let Some(p_end) = find_balanced_element_end(inner, p_start, "w:p") {
                let p_xml = &inner[p_start..p_end];
                let text = extract_all_text(p_xml);
                let trimmed = text.trim();
                let lower = trimmed.to_lowercase();

                let patched_p = if clear_remaining_penyusun {
                    if !trimmed.is_empty() {
                        replace_paragraph_text(p_xml, "")
                    } else {
                        p_xml.to_string()
                    }
                } else if lower.contains("rencana pembelajaran semester") && lower.contains("mata kuliah") {
                    replace_split_cover_title(
                        p_xml,
                        "RENCANA PEMBELAJARAN SEMESTER (RPS)",
                        &format!("MATA KULIAH {}", data.mk.nama.to_uppercase()),
                    )
                } else if lower.starts_with("tim penyusun") {
                    clear_remaining_penyusun = true;
                    replace_split_cover_title(p_xml, "Tim Penyusun :", &penyusun_multi)
                } else if lower.contains("teknologi rekayasa") || lower.starts_with("d-iv") || lower.starts_with("d4") {
                    replace_paragraph_text(p_xml, &prodi_short)
                } else if lower.starts_with("politeknik negeri") && trimmed.len() > 20 {
                    replace_paragraph_text(p_xml, &data.prodi.institusi.to_uppercase())
                } else if trimmed.len() == 4 && trimmed.chars().all(|c| c.is_ascii_digit()) {
                    replace_paragraph_text(p_xml, year)
                } else {
                    patch_cover_paragraph(p_xml, &text, "", data)
                };

                out_inner.push_str(&patched_p);
                pos = p_end;
                continue;
            }
        }
        out_inner.push_str(&inner[pos..]);
        break;
    }

    format!("{}{out_inner}{}", &txbx[..open_end], &txbx[close_start..])
}

fn replace_split_cover_title(p_xml: &str, top_line: &str, bottom_lines: &str) -> String {
    let Some(open_end) = p_xml.find('>').map(|i| i + 1) else {
        return p_xml.to_string();
    };
    let Some(close_start) = p_xml.rfind("</w:p>") else {
        return p_xml.to_string();
    };

    let mut p_pr = String::new();
    if let Some(rel) = p_xml[open_end..close_start].find("<w:pPr") {
        let s = open_end + rel;
        if let Some(e) = find_balanced_element_end(p_xml, s, "w:pPr") {
            p_pr = p_xml[s..e].to_string();
        }
    }

    let mut run_prs: Vec<String> = Vec::new();
    let mut rpos = open_end;
    while rpos < close_start {
        if let Some(rel) = find_next_open_tag(&p_xml[rpos..close_start], "w:r") {
            let rs = rpos + rel;
            if let Some(re) = find_balanced_element_end(p_xml, rs, "w:r") {
                let r_xml = &p_xml[rs..re];
                let rpr = if let Some(pr_rel) = r_xml.find("<w:rPr") {
                    if let Some(pr_end) = find_balanced_element_end(r_xml, pr_rel, "w:rPr") {
                        r_xml[pr_rel..pr_end].to_string()
                    } else {
                        String::new()
                    }
                } else {
                    String::new()
                };
                if r_xml.contains("<w:t") {
                    run_prs.push(rpr);
                }
                rpos = re;
                continue;
            }
        }
        break;
    }

    let first_rpr = run_prs.first().cloned().unwrap_or_default();
    let last_rpr = run_prs.last().cloned().unwrap_or_else(|| first_rpr.clone());

    let mut runs = format!(
        "<w:r>{first_rpr}<w:t xml:space=\"preserve\">{}</w:t></w:r>",
        xml_escape(top_line)
    );
    for line in bottom_lines.split('\n') {
        runs.push_str(&format!("<w:r>{last_rpr}<w:br/></w:r>"));
        runs.push_str(&format!(
            "<w:r>{last_rpr}<w:t xml:space=\"preserve\">{}</w:t></w:r>",
            xml_escape(line)
        ));
    }

    format!("{}{p_pr}{runs}</w:p>", &p_xml[..open_end])
}

fn patch_cover_paragraph(p_xml: &str, text: &str, prev_para_lower: &str, data: &RpsExportData<'_>) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() || p_xml.contains("<w:drawing") || p_xml.contains("<w:pict") {
        return p_xml.to_string();
    }

    let lower = trimmed.to_lowercase();
    let (year, penyusun) = cover_year_and_penyusun(data);
    let penyusun_multi = format_multiline_names(penyusun);

    let cover_meta = data.template.schema_json.get("cover_analysis");
    let detected_mk = cover_meta
        .and_then(|c| c.get("detected_mk_title"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_lowercase());
    let detected_penyusun = cover_meta
        .and_then(|c| c.get("detected_penyusun"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_lowercase());
    let detected_tahun = cover_meta
        .and_then(|c| c.get("detected_tahun"))
        .and_then(|v| v.as_str())
        .map(str::trim);

    if lower.starts_with("rencana pembelajaran semester (rps) mata kuliah") {
        return replace_split_cover_title(
            p_xml,
            "RENCANA PEMBELAJARAN SEMESTER (RPS)",
            &format!("MATA KULIAH {}", data.mk.nama.to_uppercase()),
        );
    }
    if lower.starts_with("mata kuliah ") && !lower.contains("kode") {
        return replace_paragraph_text(p_xml, &format!("MATA KULIAH {}", data.mk.nama.to_uppercase()));
    }
    if lower.starts_with("tim penyusun") {
        if lower == "tim penyusun rps:" || lower == "tim penyusun:" || lower == "tim penyusun" {
            return p_xml.to_string();
        }
        return replace_split_cover_title(p_xml, "Tim Penyusun RPS:", &penyusun_multi);
    }
    if prev_para_lower.starts_with("tim penyusun") && !lower.starts_with("program studi") {
        return replace_paragraph_text(p_xml, &penyusun_multi);
    }
    if prev_para_lower == "mata kuliah"
        || lower == "multimedia"
        || lower == "sistem operasi jaringan"
        || detected_mk.as_deref() == Some(lower.as_str())
    {
        return replace_paragraph_text(p_xml, &data.mk.nama);
    }
    if prev_para_lower == "oleh"
        || (lower.contains("eka wahyu sholeha") && trimmed.len() < 80)
        || detected_penyusun.as_deref() == Some(lower.as_str())
    {
        return replace_paragraph_text(p_xml, &penyusun_multi);
    }
    if (trimmed.len() == 4 && trimmed.chars().all(|c| c.is_ascii_digit())) || detected_tahun == Some(trimmed) {
        return replace_paragraph_text(p_xml, year);
    }
    if lower.starts_with("program studi ") && !lower.contains("jurusan") {
        let prodi_name = data.prodi.nama.to_uppercase();
        let label = if prodi_name.starts_with("PROGRAM STUDI") {
            prodi_name
        } else {
            format!("PROGRAM STUDI {prodi_name}")
        };
        return replace_paragraph_text(p_xml, &label);
    }
    if lower.starts_with("politeknik negeri") {
        return replace_paragraph_text(p_xml, &data.prodi.institusi.to_uppercase());
    }

    p_xml.to_string()
}

fn patch_table(tbl_xml: &str, _table_idx: usize, rubrik_ctx: &str, data: &RpsExportData<'_>) -> String {
    let Some((prefix, rows, suffix)) = split_table_rows(tbl_xml) else {
        return tbl_xml.to_string();
    };
    if rows.is_empty() {
        return tbl_xml.to_string();
    }

    let table_text: String = rows
        .iter()
        .map(|r| extract_all_text(r))
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    let header_text = extract_all_text(&rows[0]).to_lowercase();

    // 1. Cover Jurusan/Prodi mini-table (RPS Baru Table 0)
    if rows.len() <= 3 && table_text.contains("program studi") && table_text.contains("jurusan") {
        let mut out_rows = rows;
        let prodi_short = data.prodi.nama.strip_prefix("D4 ").unwrap_or(&data.prodi.nama);
        if let Some(r0) = out_rows.first_mut() {
            *r0 = replace_row_cells_multiline(r0, &[&["Program Studi", prodi_short]]);
        }
        if out_rows.len() >= 2 {
            let jur = if data.prodi.jurusan.to_lowercase().starts_with("jurusan") {
                data.prodi.jurusan.clone()
            } else {
                format!("Jurusan {}", data.prodi.jurusan)
            };
            out_rows[1] = replace_row_cells(&out_rows[1], &[jur]);
        }
        return format!("{prefix}{}{suffix}", out_rows.join(""));
    }

    // 2. Identitas RPS utama (ada 'nama mata kuliah' & 'kode mk'/'kode mata kuliah')
    if table_text.contains("nama mata kuliah") && table_text.contains("capaian pembelajaran") {
        return patch_identity_table(&prefix, &rows, &suffix, data);
    }

    // 3. Checklist Komponen Penilaian x CPMK (RPS Lama Table 1)
    if header_text.contains("komponen penilaian") && table_text.contains("aktivitas partisipatif") {
        return patch_checklist_table(&prefix, &rows, &suffix, data);
    }

    // 4. Tabel Rencana Pembelajaran Mingguan (10 kolom)
    if header_text.contains("minggu") && header_text.contains("bahan kajian") {
        return patch_weekly_table(&prefix, &rows, &suffix, data);
    }

    // 5. Tabel Komponen Penilaian PjBL (RPS Lama Table 3)
    if header_text.contains("komponen penilaian") && header_text.contains("bobot (%)") {
        return patch_pjbl_penilaian_table(&prefix, &rows, &suffix, data);
    }

    // 6. Rubrik Penilaian Sikap (RPS Baru Table 3)
    if header_text.contains("komponen penilaian")
        && table_text.contains("kehadiran")
        && table_text.contains("keaktifan")
    {
        return patch_sikap_table(&prefix, &rows, &suffix, data);
    }

    // 7. Tabel Kisi-kisi Soal (Tugas / UTS / UAS di RPS Baru)
    if header_text.contains("no soal") && header_text.contains("kisi-kisi") {
        return patch_kisi_table(&prefix, &rows, &suffix, rubrik_ctx, data);
    }

    // 8. Tabel Rubrik Kerja / Laporan / Ujian Praktikum (RPS Baru)
    if header_text.contains("deskripsi kerja")
        || header_text.contains("deskripsi laporan")
        || header_text.contains("deskripsi keterampilan")
    {
        return patch_rubrik_table(&prefix, &rows, &suffix, rubrik_ctx, data);
    }

    tbl_xml.to_string()
}

fn patch_identity_table(prefix: &str, rows: &[String], suffix: &str, data: &RpsExportData<'_>) -> String {
    let mut out_rows: Vec<String> = Vec::new();
    let mut i = 0usize;

    while i < rows.len() {
        let row_text = extract_all_text(&rows[i]).to_lowercase();
        let cells = split_row_cells(&rows[i]);

        // Row 0: Header institusi & nama MK / semester
        if i == 0 {
            let mut vals: Vec<Option<Vec<String>>> = Vec::with_capacity(cells.len());
            for (c_idx, c) in cells.iter().enumerate() {
                if c.contains("<w:drawing") || c.contains("<w:pict") {
                    vals.push(None);
                } else if c_idx == cells.len() - 1 {
                    let para_cnt = count_paragraphs(c);
                    let cell_lower = extract_all_text(c).to_lowercase();
                    let prodi_line = format!("PROGRAM STUDI {}", data.prodi.nama.to_uppercase());
                    let jur_line = if data.prodi.jurusan.to_lowercase().starts_with("jurusan") {
                        data.prodi.jurusan.to_uppercase()
                    } else {
                        format!("JURUSAN {}", data.prodi.jurusan.to_uppercase())
                    };
                    let inst_line = data.prodi.institusi.to_uppercase();
                    if cell_lower.contains("semester") || para_cnt >= 5 {
                        let sem_line = format!("Semester {} {}", data.rps.semester_label, data.rps.tahun_ajaran);
                        vals.push(Some(vec![prodi_line, jur_line, inst_line, sem_line]));
                    } else if para_cnt >= 4 {
                        vals.push(Some(vec![prodi_line, data.mk.nama.to_uppercase(), jur_line, inst_line]));
                    } else {
                        vals.push(Some(vec![prodi_line, jur_line, inst_line]));
                    }
                } else {
                    vals.push(None);
                }
            }
            out_rows.push(replace_row_cells_opt_paragraphs(&rows[i], &vals));
            i += 1;
            continue;
        }

        // Baris data setelah "Nama Mata Kuliah"
        if i > 0
            && extract_all_text(&rows[i - 1])
                .to_lowercase()
                .contains("nama mata kuliah")
        {
            let vals = if cells.len() >= 6 {
                vec![
                    data.mk.nama.clone(),
                    data.mk.kode.clone(),
                    format!("Teori: {} SKS", data.mk.sks_teori),
                    format!("Praktikum: {} SKS", data.mk.sks_praktik),
                    data.mk.semester.to_string(),
                    data.rps.revisi_ke.clone(),
                ]
            } else {
                vec![
                    data.mk.nama.clone(),
                    data.mk.kode.clone(),
                    format!(
                        "{} SKS (Teori: {}, Praktikum: {})",
                        data.mk.sks, data.mk.sks_teori, data.mk.sks_praktik
                    ),
                    data.mk.semester.to_string(),
                    data.rps.revisi_ke.clone(),
                ]
            };
            out_rows.push(replace_row_cells(&rows[i], &vals));
            i += 1;
            continue;
        }

        // Baris data setelah "Otorisasi" / "Pengesahan"
        if i > 0 {
            let prev = extract_all_text(&rows[i - 1]).to_lowercase();
            let is_auth_row = (prev.contains("penyusun rps") && prev.contains("koordinator mk"))
                || ((prev.contains("otorisasi") || prev.contains("pengesahan"))
                    && (prev.contains("koordinator") || prev.contains("pengembang") || prev.contains("prodi")));
            if is_auth_row {
                let raw_penyusun = data
                    .rps
                    .penyusun_rps
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .or(data.rps.dosen_pengampu.as_deref())
                    .unwrap_or("-");
                let penyusun = format_numbered_names(raw_penyusun);
                let koor_mk = format_multiline_names(data.rps.koordinator_mk.as_deref().unwrap_or("-"));
                let dosen = format_multiline_names(data.rps.dosen_pengampu.as_deref().unwrap_or("-"));
                let kaprodi = format_multiline_names(data.rps.koordinator_prodi.as_deref().unwrap_or("-"));
                let tgl = format!(
                    "Tanggal Pengesahan:\n{}",
                    data.rps.tanggal_pengesahan.as_deref().unwrap_or("-")
                );

                let row_cells = split_row_cells(&rows[i]);
                let mut patched_cells: Vec<String> = Vec::with_capacity(row_cells.len());
                for (c_idx, cell) in row_cells.iter().enumerate() {
                    let updated = match c_idx {
                        0 => replace_cell_text(cell, &tgl),
                        1 => replace_signature_cell(
                            cell,
                            &penyusun,
                            &[data.signatures.penyusun_rps.as_ref().map(|_| "rIdTtdPenyusun")],
                            false,
                        ),
                        2 => replace_signature_cell(
                            cell,
                            &koor_mk,
                            &[data.signatures.koordinator_mk.as_ref().map(|_| "rIdTtdKoorMk")],
                            true,
                        ),
                        3 => replace_signature_cell(
                            cell,
                            &dosen,
                            &[
                                data.signatures.dosen_pengampu.as_ref().map(|_| "rIdTtdDosen"),
                                data.signatures.dosen_pengampu_2.as_ref().map(|_| "rIdTtdDosen2"),
                            ],
                            true,
                        ),
                        4 => replace_signature_cell(
                            cell,
                            &kaprodi,
                            &[data.signatures.koordinator_prodi.as_ref().map(|_| "rIdTtdKaprodi")],
                            true,
                        ),
                        _ => cell.clone(),
                    };
                    patched_cells.push(updated);
                }

                out_rows.push(rebuild_row_with_cells(&rows[i], &patched_cells));
                i += 1;
                continue;
            }
        }

        // Deskripsi MK
        if row_text.starts_with("deskripsi") {
            let label = extract_all_text(cells.first().map(String::as_str).unwrap_or(""));
            out_rows.push(replace_row_cells(
                &rows[i],
                &[label, data.rps.deskripsi_mk.clone().unwrap_or_default()],
            ));
            i += 1;
            continue;
        }

        // Tujuan MK
        if row_text.starts_with("tujuan") {
            let label = extract_all_text(cells.first().map(String::as_str).unwrap_or(""));
            out_rows.push(replace_row_cells(
                &rows[i],
                &[label, data.rps.tujuan_mk.clone().unwrap_or_default()],
            ));
            i += 1;
            continue;
        }

        // Section CPL
        if row_text.contains("capaian pembelajaran lulusan") {
            out_rows.push(rows[i].clone());
            i += 1;
            let tpl_row = rows.get(i).cloned();
            while i < rows.len()
                && !extract_all_text(&rows[i])
                    .to_lowercase()
                    .contains("capaian pembelajaran mata kuliah")
            {
                i += 1;
            }
            if let Some(tpl) = tpl_row {
                if data.cpls.is_empty() {
                    out_rows.push(replace_row_cells(&tpl, &["-".into(), "-".into()]));
                } else {
                    for cpl in data.cpls {
                        out_rows.push(replace_row_cells(&tpl, &[cpl.kode.clone(), cpl.deskripsi.clone()]));
                    }
                }
            }
            continue;
        }

        // Section CPMK
        if row_text.contains("capaian pembelajaran mata kuliah") && !row_text.contains("sub") {
            out_rows.push(rows[i].clone());
            i += 1;
            let tpl_row = rows.get(i).cloned();
            while i < rows.len() {
                let t = extract_all_text(&rows[i]).to_lowercase();
                if t.contains("kemampuan akhir") || t.contains("sub - capaian") || t.contains("sub-capaian") {
                    break;
                }
                i += 1;
            }
            if let Some(tpl) = tpl_row {
                if data.cpmks.is_empty() {
                    out_rows.push(replace_row_cells(&tpl, &["-".into(), "-".into()]));
                } else {
                    for cpmk in data.cpmks {
                        out_rows.push(replace_row_cells(&tpl, &[cpmk.kode.clone(), cpmk.deskripsi.clone()]));
                    }
                }
            }
            continue;
        }

        // Section Sub-CPMK
        if row_text.contains("kemampuan akhir tiap tahapan") || row_text.contains("sub - capaian pembelajaran") {
            out_rows.push(rows[i].clone());
            i += 1;
            let tpl_row = rows.get(i).cloned();
            while i < rows.len() {
                let t = extract_all_text(&rows[i]).to_lowercase();
                if t.contains("komposisi penilaian") || t.contains("daftar pustaka") {
                    break;
                }
                i += 1;
            }
            if let Some(tpl) = tpl_row {
                if data.sub_cpmks.is_empty() {
                    out_rows.push(replace_row_cells(&tpl, &["-".into(), "-".into()]));
                } else {
                    for sub in data.sub_cpmks {
                        out_rows.push(replace_row_cells(&tpl, &[sub.kode.clone(), sub.uraian.clone()]));
                    }
                }
            }
            continue;
        }

        // Section Komposisi Penilaian (di dalam RPS Baru, mempertahankan vMerge kategori/bentuk/ket)
        if row_text.contains("bentuk pembelajaran") && row_text.contains("komponen yang dinilai") {
            out_rows.push(rows[i].clone());
            i += 1;
            let tpl_row = rows.get(i).cloned();
            let mut total_row = None;
            while i < rows.len() {
                let t = extract_all_text(&rows[i]).to_lowercase();
                if t.starts_with("total") {
                    total_row = Some(rows[i].clone());
                    i += 1;
                    break;
                }
                if t.contains("daftar pustaka") {
                    break;
                }
                i += 1;
            }
            if let Some(tpl) = tpl_row {
                let pen = data.penilaians;
                for idx in 0..pen.len() {
                    let p = &pen[idx];
                    let same_prev_kat = idx > 0 && pen[idx - 1].kategori == p.kategori;
                    let same_next_kat = idx + 1 < pen.len() && pen[idx + 1].kategori == p.kategori;
                    let same_prev_ben = same_prev_kat && pen[idx - 1].bentuk_penilaian == p.bentuk_penilaian;
                    let same_next_ben = same_next_kat && pen[idx + 1].bentuk_penilaian == p.bentuk_penilaian;
                    let ket_cur = p.keterangan.as_deref().unwrap_or("-");
                    let same_prev_ket = idx > 0
                        && ket_cur != "-"
                        && same_prev_ben
                        && pen[idx - 1].keterangan.as_deref().unwrap_or("-") == ket_cur;
                    let same_next_ket = idx + 1 < pen.len()
                        && ket_cur != "-"
                        && same_next_ben
                        && pen[idx + 1].keterangan.as_deref().unwrap_or("-") == ket_cur;

                    let c0 = if same_prev_kat {
                        String::new()
                    } else {
                        p.kategori.clone()
                    };
                    let c1 = if same_prev_ben {
                        String::new()
                    } else {
                        p.bentuk_penilaian.clone()
                    };
                    let c4 = if same_prev_ket {
                        String::new()
                    } else {
                        ket_cur.to_string()
                    };

                    let mut row_xml = replace_row_cells(
                        &tpl,
                        &[c0, c1, p.komponen.clone(), format!("{:.0} %", p.bobot_persen), c4],
                    );
                    row_xml = apply_row_vmerge(
                        &row_xml,
                        &[
                            vmerge_mode(same_prev_kat, same_next_kat),
                            vmerge_mode(same_prev_ben, same_next_ben),
                            None,
                            None,
                            vmerge_mode(same_prev_ket, same_next_ket),
                        ],
                    );
                    out_rows.push(row_xml);
                }
            }
            if let Some(tr) = total_row {
                let total: f64 = data.penilaians.iter().map(|p| p.bobot_persen).sum();
                out_rows.push(replace_row_cells(
                    &tr,
                    &["Total".into(), format!("{total:.0} %"), String::new()],
                ));
            }
            continue;
        }

        // Daftar Pustaka
        if row_text.contains("daftar pustaka") {
            out_rows.push(rows[i].clone());
            i += 1;
            if i < rows.len() {
                let pustaka = format!(
                    "Utama:\n{}\n\nPendukung:\n{}",
                    data.rps.pustaka_utama.as_deref().unwrap_or("-"),
                    data.rps.pustaka_pendukung.as_deref().unwrap_or("-")
                );
                out_rows.push(replace_row_cells(&rows[i], &[pustaka]));
                i += 1;
            }
            continue;
        }

        out_rows.push(rows[i].clone());
        i += 1;
    }

    format!("{prefix}{}{suffix}", out_rows.join(""))
}

fn patch_checklist_table(prefix: &str, rows: &[String], suffix: &str, data: &RpsExportData<'_>) -> String {
    let mut out_rows = Vec::with_capacity(rows.len());
    let cpmk_code = data
        .cpmks
        .iter()
        .map(|c| c.kode.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let comp_names: Vec<String> = data.penilaians.iter().map(|p| p.komponen.to_lowercase()).collect();

    for (idx, r) in rows.iter().enumerate() {
        let t = extract_all_text(r).to_lowercase();
        let cell_count = split_row_cells(r).len();
        if idx == 0 {
            out_rows.push(replace_row_cells(
                r,
                &[
                    "Komponen Penilaian".into(),
                    if cpmk_code.is_empty() {
                        "CPMK".into()
                    } else {
                        cpmk_code.clone()
                    },
                ],
            ));
        } else if t.contains("daftar referensi") {
            let pustaka = format!(
                "Daftar Referensi\n{}\n{}",
                data.rps.pustaka_utama.as_deref().unwrap_or("-"),
                data.rps.pustaka_pendukung.as_deref().unwrap_or("")
            );
            if cell_count == 1 {
                out_rows.push(replace_row_cells(r, &[pustaka]));
            } else {
                let ref_only = format!(
                    "{}\n{}",
                    data.rps.pustaka_utama.as_deref().unwrap_or("-"),
                    data.rps.pustaka_pendukung.as_deref().unwrap_or("")
                );
                out_rows.push(replace_row_cells(r, &["Daftar Referensi".into(), ref_only]));
            }
        } else if cell_count >= 2 {
            let label = extract_all_text(&split_row_cells(r)[0]);
            let lower = label.to_lowercase();
            let has_match = comp_names.is_empty()
                || lower.contains("keaktifan")
                || lower.contains("kehadiran")
                || comp_names.iter().any(|c| {
                    lower.contains(c)
                        || c.contains(
                            lower.trim_start_matches(|ch: char| ch.is_ascii_digit() || ch == '.' || ch == ' '),
                        )
                });
            let mark = if has_match { "✓" } else { "-" };
            out_rows.push(replace_row_cells(r, &[label, mark.into()]));
        } else {
            out_rows.push(r.clone());
        }
    }
    format!("{prefix}{}{suffix}", out_rows.join(""))
}

fn patch_weekly_table(prefix: &str, rows: &[String], suffix: &str, data: &RpsExportData<'_>) -> String {
    if rows.len() < 2 {
        return format!("{prefix}{}{suffix}", rows.join(""));
    }

    let header_row = rows[0].clone();
    let raw_normal_tpl = rows
        .iter()
        .skip(1)
        .find(|r| split_row_cells(r).len() >= 9)
        .cloned()
        .unwrap_or_else(|| rows[1].clone());
    let normal_tpl = strip_row_vmerge(&raw_normal_tpl);
    let exam_tpl = rows
        .iter()
        .skip(1)
        .find(|r| split_row_cells(r).len() <= 5)
        .cloned()
        .unwrap_or_else(|| normal_tpl.clone());

    let eval_mode = data
        .template
        .schema_json
        .get("evaluation_mode")
        .and_then(|v| v.as_str())
        .unwrap_or("formatif_sumatif");
    let group_half_weights = eval_mode != "pjbl_komponen";
    let computed_block_label = compute_half_semester_bobot_label(data.penilaians);

    let mut out_rows = vec![header_row];
    for (idx, m) in data.minggus.iter().enumerate() {
        if m.is_ujian {
            let exam_cell_count = split_row_cells(&exam_tpl).len();
            if exam_cell_count == 1 {
                out_rows.push(replace_row_cells(&exam_tpl, &[m.kemampuan_akhir.to_uppercase()]));
            } else if exam_cell_count <= 4 {
                out_rows.push(replace_row_cells(
                    &exam_tpl,
                    &[
                        m.minggu_ke.clone(),
                        m.kemampuan_akhir.clone(),
                        format!("{:.0} %", m.bobot_persen),
                        m.referensi.clone().unwrap_or_default(),
                    ],
                ));
            } else {
                out_rows.push(replace_row_cells(
                    &normal_tpl,
                    &[
                        m.minggu_ke.clone(),
                        m.kemampuan_akhir.clone(),
                        clean_bahan_kajian_text(m.bahan_kajian.as_deref().unwrap_or_default()),
                        m.metode_pembelajaran.clone().unwrap_or_default(),
                        m.alokasi_waktu.clone().unwrap_or_default(),
                        m.pengalaman_belajar.clone().unwrap_or_default(),
                        m.kriteria_penilaian.clone().unwrap_or_default(),
                        m.indikator_penilaian.clone().unwrap_or_default(),
                        format!("{:.0} %", m.bobot_persen),
                        m.referensi.clone().unwrap_or_default(),
                    ],
                ));
            }
        } else {
            let bentuk_metode = format!(
                "Bentuk Pembelajaran:\n{}\n\nKegiatan Pembelajaran:\n-Belajar Terbimbing;\n-Penugasan Terstruktur;\n-Kegiatan Mandiri\n\nMetode Pembelajaran:\n{}\n\nModalitas Pembelajaran:\n{}",
                m.bentuk_pembelajaran.as_deref().unwrap_or("Kuliah"),
                m.metode_pembelajaran
                    .as_deref()
                    .unwrap_or("Diskusi Kelompok, Case Study, Problem Based Learning"),
                m.modalitas
                    .as_deref()
                    .unwrap_or("-Auditori dan Visual secara daring\n-Kinestetik secara luring"),
            );

            let prev_is_teaching = idx > 0 && !data.minggus[idx - 1].is_ujian;
            let next_is_teaching = idx + 1 < data.minggus.len() && !data.minggus[idx + 1].is_ujian;

            let (bobot_str, col8_vmerge) = if group_half_weights {
                let lbl = m
                    .bobot_mingguan_json
                    .get("label")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.trim().is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| computed_block_label.clone());
                let text = if prev_is_teaching { String::new() } else { lbl };
                (text, vmerge_mode(prev_is_teaching, next_is_teaching))
            } else {
                (format!("{:.1}%", m.bobot_persen), None)
            };

            let mut row_xml = replace_row_cells(
                &normal_tpl,
                &[
                    m.minggu_ke.clone(),
                    m.kemampuan_akhir.clone(),
                    clean_bahan_kajian_text(m.bahan_kajian.as_deref().unwrap_or_default()),
                    bentuk_metode,
                    m.alokasi_waktu.clone().unwrap_or_default(),
                    m.pengalaman_belajar.clone().unwrap_or_default(),
                    m.kriteria_penilaian.clone().unwrap_or_default(),
                    m.indikator_penilaian.clone().unwrap_or_default(),
                    bobot_str,
                    m.referensi.clone().unwrap_or_default(),
                ],
            );
            if let Some(mode) = col8_vmerge {
                row_xml = apply_row_vmerge(
                    &row_xml,
                    &[None, None, None, None, None, None, None, None, Some(mode), None],
                );
            }
            out_rows.push(row_xml);
        }
    }

    format!("{prefix}{}{suffix}", out_rows.join(""))
}

fn compute_half_semester_bobot_label(penilaians: &[RpsPenilaian]) -> String {
    let lines: Vec<String> = penilaians
        .iter()
        .filter(|p| {
            let k = p.komponen.to_lowercase();
            !k.contains("uts") && !k.contains("uas")
        })
        .map(|p| {
            let short = p.komponen.split('(').next().unwrap_or(&p.komponen).trim();
            let half = p.bobot_persen / 2.0;
            if (half - half.round()).abs() < 0.05 {
                format!("• {short} {:.0} %", half.round())
            } else {
                format!("• {short} {half:.1} %")
            }
        })
        .collect();
    if lines.is_empty() {
        "• Sikap 10 %\n• Tugas 10 %".to_string()
    } else {
        lines.join("\n")
    }
}

fn patch_pjbl_penilaian_table(prefix: &str, rows: &[String], suffix: &str, data: &RpsExportData<'_>) -> String {
    if rows.len() < 3 {
        return format!("{prefix}{}{suffix}", rows.join(""));
    }

    let header = rows[0].clone();
    let group_tpl = rows
        .iter()
        .skip(1)
        .find(|r| split_row_cells(r).len() == 2 && !extract_all_text(r).to_lowercase().contains("total"))
        .cloned();
    let item_tpl = rows
        .iter()
        .skip(1)
        .find(|r| split_row_cells(r).len() >= 4 && !extract_all_text(r).to_lowercase().contains("total"))
        .cloned()
        .unwrap_or_else(|| rows[1].clone());
    let total_tpl = rows
        .iter()
        .find(|r| extract_all_text(r).to_lowercase().contains("total"));

    let mut out_rows = vec![header];
    let mut group_order: Vec<String> = Vec::new();
    for p in data.penilaians {
        if !group_order.contains(&p.kategori) {
            group_order.push(p.kategori.clone());
        }
    }

    if let Some(gtpl) = group_tpl {
        for (g_idx, cat) in group_order.iter().enumerate() {
            out_rows.push(replace_row_cells(&gtpl, &[(g_idx + 1).to_string(), cat.clone()]));
            for p in data.penilaians.iter().filter(|x| &x.kategori == cat) {
                out_rows.push(replace_row_cells(
                    &item_tpl,
                    &[
                        String::new(),
                        p.komponen.clone(),
                        format!("{:.0}", p.bobot_persen),
                        p.keterangan.clone().or_else(|| p.kriteria.clone()).unwrap_or_default(),
                    ],
                ));
            }
        }
    } else {
        for (idx, p) in data.penilaians.iter().enumerate() {
            out_rows.push(replace_row_cells(
                &item_tpl,
                &[
                    (idx + 1).to_string(),
                    format!("{} — {}", p.kategori, p.komponen),
                    format!("{:.0}", p.bobot_persen),
                    p.keterangan.clone().or_else(|| p.kriteria.clone()).unwrap_or_default(),
                ],
            ));
        }
    }

    if let Some(tr) = total_tpl {
        let total: f64 = data.penilaians.iter().map(|p| p.bobot_persen).sum();
        out_rows.push(replace_row_cells(
            tr,
            &["Total Bobot (%)".into(), format!("{total:.0}"), String::new()],
        ));
    }

    format!("{prefix}{}{suffix}", out_rows.join(""))
}

fn patch_sikap_table(prefix: &str, rows: &[String], suffix: &str, data: &RpsExportData<'_>) -> String {
    let Some(rubrik) = data.rubriks.iter().find(|r| r.tipe == "sikap") else {
        return format!("{prefix}{}{suffix}", rows.join(""));
    };
    let Some(items) = rubrik.items_json.as_array() else {
        return format!("{prefix}{}{suffix}", rows.join(""));
    };
    let Some(keaktifan_hdr_idx) = rows
        .iter()
        .position(|r| extract_all_text(r).to_lowercase().contains("deskripsi keaktifan"))
    else {
        return format!("{prefix}{}{suffix}", rows.join(""));
    };
    let Some(tpl) = rows.get(keaktifan_hdr_idx + 1).cloned() else {
        return format!("{prefix}{}{suffix}", rows.join(""));
    };

    let mut out_rows: Vec<String> = rows[..=keaktifan_hdr_idx].to_vec();
    for item in items {
        if let Some(obj) = item.as_object() {
            let (desc, skor) = extract_desc_and_skor(obj);
            out_rows.push(replace_row_cells_opt(&tpl, &[Some(desc), Some(skor), None]));
        }
    }

    format!("{prefix}{}{suffix}", out_rows.join(""))
}

fn patch_kisi_table(prefix: &str, rows: &[String], suffix: &str, rubrik_ctx: &str, data: &RpsExportData<'_>) -> String {
    let Some(rubrik) = data.rubriks.iter().find(|r| r.tipe == rubrik_ctx) else {
        return format!("{prefix}{}{suffix}", rows.join(""));
    };
    let Some(items) = rubrik.items_json.as_array() else {
        return format!("{prefix}{}{suffix}", rows.join(""));
    };
    if rows.len() < 2 || items.is_empty() {
        return format!("{prefix}{}{suffix}", rows.join(""));
    }

    let header = rows[0].clone();
    let tpl = rows[1].clone();
    let mut out_rows = vec![header];

    for (idx, item) in items.iter().enumerate() {
        if let Some(obj) = item.as_object() {
            let no = value_to_string(obj.get("No Soal").or_else(|| obj.get("no")));
            let kisi = value_to_string(obj.get("Kisi-kisi Soal").or_else(|| obj.get("kisi")));
            let bahasan = value_to_string(obj.get("Pokok Bahasan").or_else(|| obj.get("pokok_bahasan")));
            let sub = value_to_string(obj.get("Sub-CPMK").or_else(|| obj.get("sub_cpmk")));
            let panduan = value_to_string(obj.get("Panduan Skoring").or_else(|| obj.get("panduan")));
            let skor = value_to_string(obj.get("Skor").or_else(|| obj.get("skor")));
            out_rows.push(replace_row_cells(
                &tpl,
                &[
                    if no.is_empty() { (idx + 1).to_string() } else { no },
                    kisi,
                    bahasan,
                    sub,
                    panduan,
                    skor,
                ],
            ));
        }
    }

    format!("{prefix}{}{suffix}", out_rows.join(""))
}

fn patch_rubrik_table(
    prefix: &str,
    rows: &[String],
    suffix: &str,
    rubrik_ctx: &str,
    data: &RpsExportData<'_>,
) -> String {
    let Some(rubrik) = data.rubriks.iter().find(|r| r.tipe == rubrik_ctx) else {
        return format!("{prefix}{}{suffix}", rows.join(""));
    };
    let Some(items) = rubrik.items_json.as_array() else {
        return format!("{prefix}{}{suffix}", rows.join(""));
    };
    if rows.len() < 2 || items.is_empty() {
        return format!("{prefix}{}{suffix}", rows.join(""));
    }

    let header = rows[0].clone();
    let tpl = rows[1].clone();
    let mut out_rows = vec![header];
    for item in items {
        if let Some(obj) = item.as_object() {
            let (desc, skor) = extract_desc_and_skor(obj);
            out_rows.push(replace_row_cells(&tpl, &[desc, skor]));
        }
    }
    format!("{prefix}{}{suffix}", out_rows.join(""))
}

fn extract_desc_and_skor(obj: &serde_json::Map<String, serde_json::Value>) -> (String, String) {
    let mut desc = String::new();
    let mut skor = String::new();
    for (k, v) in obj {
        let kl = k.to_lowercase();
        let val = value_to_string(Some(v));
        if kl.contains("skor") || kl.contains("nilai") {
            skor = val;
        } else if desc.is_empty() {
            desc = val;
        }
    }
    (desc, skor)
}

/// Builds a `.docx` document for a Modul Ajar / Jobsheet Praktikum.
pub fn export_modul_docx(prodi: &ProdiProfile, mk: &MataKuliah, modul: &ModulAjar) -> Result<Vec<u8>, String> {
    let mut body = String::new();
    body.push_str(&para_center_bold("MODUL AJAR / JOBSHEET PRAKTIKUM", 30));
    body.push_str(&para_center_bold(&modul.judul.to_uppercase(), 26));
    body.push_str(&para_center(
        &format!("{} ({}) — Pertemuan ke-{}", mk.nama, mk.kode, modul.pertemuan_ke),
        20,
    ));
    body.push_str(&para_center(&format!("{} — {}", prodi.nama, prodi.institusi), 18));
    body.push_str(&para(""));

    let rows = vec![
        vec!["Mata Kuliah".into(), format!("{} ({})", mk.nama, mk.kode)],
        vec!["Pertemuan Ke".into(), modul.pertemuan_ke.to_string()],
        vec!["Jenis Modul".into(), modul.jenis.clone()],
        vec![
            "Tujuan Pembelajaran".into(),
            modul.tujuan_pembelajaran.clone().unwrap_or_default(),
        ],
        vec![
            "Alat, Bahan & Perangkat".into(),
            modul.alat_bahan.clone().unwrap_or_default(),
        ],
    ];
    body.push_str(&table(&[3000, 7500], &rows, false));
    body.push_str(&para(""));

    body.push_str(&heading("1. Dasar Teori"));
    body.push_str(&para(modul.dasar_teori.as_deref().unwrap_or("-")));
    body.push_str(&heading("2. Langkah Kerja / Praktikum"));
    body.push_str(&para(modul.langkah_kerja.as_deref().unwrap_or("-")));
    body.push_str(&heading("3. Lembar Kerja & Tugas Praktikum"));
    body.push_str(&para(modul.lembar_kerja.as_deref().unwrap_or("-")));
    body.push_str(&heading("4. Rubrik Evaluasi"));
    body.push_str(&para(modul.rubrik_evaluasi.as_deref().unwrap_or("-")));

    build_docx_zip(&body)
}

/// Builds a `.docx` document for Bahan Ajar.
pub fn export_bahan_docx(prodi: &ProdiProfile, mk: &MataKuliah, bahan: &BahanAjar) -> Result<Vec<u8>, String> {
    let mut body = String::new();
    body.push_str(&para_center_bold("BAHAN AJAR PERKULIAHAN", 30));
    body.push_str(&para_center_bold(&bahan.judul.to_uppercase(), 26));
    body.push_str(&para_center(
        &format!("{} ({}) — Tipe: {}", mk.nama, mk.kode, bahan.tipe),
        20,
    ));
    body.push_str(&para_center(&format!("{} — {}", prodi.nama, prodi.institusi), 18));
    body.push_str(&para(""));

    body.push_str(&heading("Ringkasan Materi"));
    body.push_str(&para(bahan.ringkasan.as_deref().unwrap_or("-")));
    body.push_str(&heading("Isi Materi Pembelajaran"));
    for line in bahan.konten_markdown.as_deref().unwrap_or("-").lines() {
        body.push_str(&para(line));
    }
    if let Some(url) = bahan.sumber_url.as_deref().filter(|u| !u.is_empty()) {
        body.push_str(&heading("Sumber Referensi"));
        body.push_str(&para(&format!(
            "{} ({url})",
            bahan.sumber_judul.as_deref().unwrap_or("Referensi Web")
        )));
    }

    build_docx_zip(&body)
}

// ---------- Low-level OOXML structure-preserving helpers ----------

fn find_outer_tag_content(xml: &str, tag: &str) -> Option<(usize, usize)> {
    let open_pat = format!("<{tag}");
    let close_pat = format!("</{tag}>");
    let start = xml.find(&open_pat)?;
    let open_end = xml[start..].find('>')? + start + 1;
    let end = xml.rfind(&close_pat)?;
    Some((open_end, end))
}

fn split_top_level_blocks(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < body.len() {
        let rest = &body[pos..];
        let next_tbl = find_next_open_tag(rest, "w:tbl");
        let next_p = find_next_open_tag(rest, "w:p");

        let (rel_start, tag) = match (next_tbl, next_p) {
            (Some(t), Some(p)) if t < p => (t, "w:tbl"),
            (Some(_), Some(p)) => (p, "w:p"),
            (Some(t), None) => (t, "w:tbl"),
            (None, Some(p)) => (p, "w:p"),
            (None, None) => {
                out.push(rest.to_string());
                break;
            }
        };

        if rel_start > 0 {
            out.push(rest[..rel_start].to_string());
        }
        let abs_start = pos + rel_start;
        if let Some(abs_end) = find_balanced_element_end(body, abs_start, tag) {
            out.push(body[abs_start..abs_end].to_string());
            pos = abs_end;
        } else {
            out.push(body[abs_start..].to_string());
            break;
        }
    }
    out
}

fn split_table_rows(tbl: &str) -> Option<(String, Vec<String>, String)> {
    let mut pos = tbl.find('>')? + 1;
    let first_tr = find_next_open_tag(&tbl[pos..], "w:tr")?;
    let prefix = tbl[..pos + first_tr].to_string();
    pos += first_tr;

    let mut rows = Vec::new();
    while pos < tbl.len() {
        if let Some(rel) = find_next_open_tag(&tbl[pos..], "w:tr") {
            let abs_start = pos + rel;
            if let Some(abs_end) = find_balanced_element_end(tbl, abs_start, "w:tr") {
                rows.push(tbl[abs_start..abs_end].to_string());
                pos = abs_end;
                continue;
            }
        }
        break;
    }
    let suffix = tbl[pos..].to_string();
    Some((prefix, rows, suffix))
}

fn split_row_cells(tr: &str) -> Vec<String> {
    let mut cells = Vec::new();
    let mut pos = 0usize;
    while pos < tr.len() {
        if let Some(rel) = find_next_open_tag(&tr[pos..], "w:tc") {
            let abs_start = pos + rel;
            if let Some(abs_end) = find_balanced_element_end(tr, abs_start, "w:tc") {
                cells.push(tr[abs_start..abs_end].to_string());
                pos = abs_end;
                continue;
            }
        }
        break;
    }
    cells
}

fn replace_row_cells(tr: &str, values: &[String]) -> String {
    let opts: Vec<Option<String>> = values.iter().cloned().map(Some).collect();
    replace_row_cells_opt(tr, &opts)
}

fn rebuild_row_with_cells(tr: &str, new_cells: &[String]) -> String {
    let mut out = String::with_capacity(tr.len());
    let mut pos = 0usize;
    let mut idx = 0usize;
    while pos < tr.len() {
        if let Some(rel) = find_next_open_tag(&tr[pos..], "w:tc") {
            let abs_start = pos + rel;
            out.push_str(&tr[pos..abs_start]);
            if let Some(abs_end) = find_balanced_element_end(tr, abs_start, "w:tc") {
                if let Some(replacement) = new_cells.get(idx) {
                    out.push_str(replacement);
                } else {
                    out.push_str(&tr[abs_start..abs_end]);
                }
                idx += 1;
                pos = abs_end;
                continue;
            }
        }
        out.push_str(&tr[pos..]);
        break;
    }
    out
}

fn replace_signature_cell(
    tc: &str,
    signer_name: &str,
    custom_rids: &[Option<&str>],
    allow_template_ttd: bool,
) -> String {
    let open_end = match tc.find('>') {
        Some(i) => i + 1,
        None => return tc.to_string(),
    };
    let Some(close_start) = tc.rfind("</w:tc>") else {
        return tc.to_string();
    };

    let mut tc_pr = String::new();
    if let Some(pr_rel) = tc[open_end..close_start].find("<w:tcPr") {
        let pr_start = open_end + pr_rel;
        if let Some(pr_end) = find_balanced_element_end(tc, pr_start, "w:tcPr") {
            tc_pr = tc[pr_start..pr_end].to_string();
        }
    }

    let mut orig_paras = Vec::new();
    let mut pos = open_end;
    while pos < close_start {
        if let Some(rel) = find_next_open_tag(&tc[pos..close_start], "w:p") {
            let p_start = pos + rel;
            if let Some(p_end) = find_balanced_element_end(tc, p_start, "w:p") {
                orig_paras.push(&tc[p_start..p_end]);
                pos = p_end;
                continue;
            }
        }
        break;
    }

    let signer_lower = signer_name.to_lowercase();
    let signer_lines: Vec<&str> = signer_name
        .split('\n')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let is_single_signer = signer_lines.len() <= 1;
    let matches_template_signer =
        allow_template_ttd && (signer_lower.contains("eka wahyu") || signer_lower.contains("budi styawan"));

    let drawing_paras: Vec<&str> = orig_paras
        .iter()
        .copied()
        .filter(|p| p.contains("<w:drawing") || p.contains("<w:pict"))
        .collect();
    let total_drawings = drawing_paras.len();
    let last_text_idx = orig_paras
        .iter()
        .rposition(|p| !p.contains("<w:drawing") && !p.contains("<w:pict") && !extract_all_text(p).trim().is_empty());

    let has_any_custom = custom_rids.iter().any(|r| r.is_some());
    if signer_lines.len() >= 2 && has_any_custom {
        let mut paired = String::new();
        let text_tpl = last_text_idx.and_then(|idx| orig_paras.get(idx).copied());
        for (i, line) in signer_lines.iter().enumerate() {
            if let Some(Some(rid)) = custom_rids.get(i) {
                if let Some(d_tpl) = drawing_paras.get(i).or_else(|| drawing_paras.first()).copied() {
                    paired.push_str(&rewrite_drawing_embed_id(d_tpl, rid));
                } else {
                    paired.push_str(&inline_ttd_paragraph(rid));
                }
            } else if allow_template_ttd {
                let l_low = line.to_lowercase();
                if l_low.contains("eka wahyu")
                    && let Some(d_eka) = drawing_paras.first().copied()
                {
                    paired.push_str(d_eka);
                } else if l_low.contains("budi styawan")
                    && let Some(d_budi) = drawing_paras
                        .iter()
                        .copied()
                        .find(|p| p.contains("rId17"))
                        .or_else(|| drawing_paras.get(1).copied())
                {
                    paired.push_str(d_budi);
                }
            }
            match text_tpl {
                Some(tp) => paired.push_str(&replace_paragraph_text(tp, line)),
                None => paired.push_str(&para_center(line, 18)),
            }
        }
        return format!("{}{tc_pr}{paired}</w:tc>", &tc[..open_end]);
    }

    let custom_rid = custom_rids.first().copied().flatten();
    let mut seen_drawing_idx = 0usize;
    let mut has_drawing_para = false;
    let mut used_custom_drawing = false;

    let mut rebuilt_paras = String::new();
    for (idx, p) in orig_paras.iter().enumerate() {
        if p.contains("<w:drawing") || p.contains("<w:pict") {
            let d_idx = seen_drawing_idx;
            seen_drawing_idx += 1;
            has_drawing_para = true;
            if let Some(rid) = custom_rid {
                if !used_custom_drawing {
                    rebuilt_paras.push_str(&rewrite_drawing_embed_id(p, rid));
                    used_custom_drawing = true;
                }
            } else if matches_template_signer {
                let keep_this = if total_drawings > 1 {
                    (d_idx == 0 && signer_lower.contains("eka wahyu"))
                        || (d_idx == 1 && signer_lower.contains("budi styawan"))
                } else {
                    signer_lower.contains("eka wahyu") || (p.contains("rId17") && signer_lower.contains("budi styawan"))
                };
                if keep_this {
                    rebuilt_paras.push_str(p);
                } else if is_single_signer {
                    // Singkirkan gambar ttd dosen lain agar hanya 1 TTD saat dosen pengampu tunggal.
                } else {
                    rebuilt_paras.push_str("<w:p/>");
                }
            } else {
                rebuilt_paras.push_str("<w:p/>");
            }
        } else if Some(idx) == last_text_idx {
            rebuilt_paras.push_str(&replace_paragraph_text(p, signer_name));
        } else if extract_all_text(p).trim().is_empty() {
            rebuilt_paras.push_str(p);
        }
    }

    if !has_drawing_para && let Some(rid) = custom_rid {
        rebuilt_paras = format!("{}{rebuilt_paras}", inline_ttd_paragraph(rid));
    }
    if last_text_idx.is_none() {
        rebuilt_paras.push_str(&para_center(signer_name, 18));
    }

    format!("{}{tc_pr}{rebuilt_paras}</w:tc>", &tc[..open_end])
}

fn rewrite_drawing_embed_id(p_xml: &str, new_rid: &str) -> String {
    if let Some(start) = p_xml.find("r:embed=\"") {
        let val_start = start + 9;
        if let Some(rel_end) = p_xml[val_start..].find('"') {
            let mut out = String::with_capacity(p_xml.len() + new_rid.len());
            out.push_str(&p_xml[..val_start]);
            out.push_str(new_rid);
            out.push_str(&p_xml[val_start + rel_end..]);
            return out;
        }
    }
    p_xml.to_string()
}

fn inline_ttd_paragraph(rid: &str) -> String {
    let doc_id: u32 = rid.bytes().fold(900u32, |acc, b| acc.wrapping_add(b as u32));
    format!(
        "<w:p><w:pPr><w:jc w:val=\"center\"/></w:pPr><w:r><w:drawing><wp:inline xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\"><wp:extent cx=\"1440000\" cy=\"540000\"/><wp:docPr id=\"{doc_id}\" name=\"TTD {rid}\"/><a:graphic xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\"><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:pic xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:nvPicPr><pic:cNvPr id=\"{doc_id}\" name=\"ttd.png\"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" r:embed=\"{rid}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"1440000\" cy=\"540000\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>"
    )
}

fn replace_row_cells_opt(tr: &str, values: &[Option<String>]) -> String {
    let mut out = String::with_capacity(tr.len());
    let mut pos = 0usize;
    let mut cell_idx = 0usize;

    while pos < tr.len() {
        if let Some(rel) = find_next_open_tag(&tr[pos..], "w:tc") {
            let abs_start = pos + rel;
            out.push_str(&tr[pos..abs_start]);
            if let Some(abs_end) = find_balanced_element_end(tr, abs_start, "w:tc") {
                let cell = &tr[abs_start..abs_end];
                if let Some(Some(new_text)) = values.get(cell_idx) {
                    out.push_str(&replace_cell_text(cell, new_text));
                } else {
                    out.push_str(cell);
                }
                cell_idx += 1;
                pos = abs_end;
                continue;
            }
        }
        out.push_str(&tr[pos..]);
        break;
    }
    out
}

fn replace_row_cells_multiline(tr: &str, values: &[&[&str]]) -> String {
    let opts: Vec<Option<Vec<String>>> = values
        .iter()
        .map(|lines| Some(lines.iter().map(|s| (*s).to_string()).collect()))
        .collect();
    replace_row_cells_opt_paragraphs(tr, &opts)
}

fn replace_row_cells_opt_paragraphs(tr: &str, values: &[Option<Vec<String>>]) -> String {
    let mut out = String::with_capacity(tr.len());
    let mut pos = 0usize;
    let mut cell_idx = 0usize;

    while pos < tr.len() {
        if let Some(rel) = find_next_open_tag(&tr[pos..], "w:tc") {
            let abs_start = pos + rel;
            out.push_str(&tr[pos..abs_start]);
            if let Some(abs_end) = find_balanced_element_end(tr, abs_start, "w:tc") {
                let cell = &tr[abs_start..abs_end];
                if let Some(Some(lines)) = values.get(cell_idx) {
                    out.push_str(&replace_cell_paragraphs_list(cell, lines));
                } else {
                    out.push_str(cell);
                }
                cell_idx += 1;
                pos = abs_end;
                continue;
            }
        }
        out.push_str(&tr[pos..]);
        break;
    }
    out
}

fn replace_cell_paragraphs_list(tc: &str, lines: &[String]) -> String {
    let open_end = match tc.find('>') {
        Some(i) => i + 1,
        None => return tc.to_string(),
    };
    let Some(close_start) = tc.rfind("</w:tc>") else {
        return tc.to_string();
    };

    let mut tc_pr = String::new();
    if let Some(pr_rel) = tc[open_end..close_start].find("<w:tcPr") {
        let pr_start = open_end + pr_rel;
        if let Some(pr_end) = find_balanced_element_end(tc, pr_start, "w:tcPr") {
            tc_pr = tc[pr_start..pr_end].to_string();
        }
    }

    let mut orig_paras = Vec::new();
    let mut pos = open_end;
    while pos < close_start {
        if let Some(rel) = find_next_open_tag(&tc[pos..close_start], "w:p") {
            let p_start = pos + rel;
            if let Some(p_end) = find_balanced_element_end(tc, p_start, "w:p") {
                orig_paras.push(&tc[p_start..p_end]);
                pos = p_end;
                continue;
            }
        }
        break;
    }

    let mut p_xml = String::new();
    for (idx, line) in lines.iter().enumerate() {
        let tpl_p = orig_paras.get(idx).or_else(|| orig_paras.last()).copied();
        match tpl_p {
            Some(p) => p_xml.push_str(&replace_paragraph_text(p, line)),
            None => p_xml.push_str(&para(line)),
        }
    }

    format!("{}{tc_pr}{p_xml}</w:tc>", &tc[..open_end])
}

fn count_paragraphs(tc: &str) -> usize {
    let mut cnt = 0usize;
    let mut pos = 0usize;
    while let Some(rel) = find_next_open_tag(&tc[pos..], "w:p") {
        cnt += 1;
        pos += rel + 4;
    }
    cnt
}

fn vmerge_mode(same_prev: bool, same_next: bool) -> Option<&'static str> {
    if !same_prev && same_next {
        Some("restart")
    } else if same_prev {
        Some("continue")
    } else {
        Some("none")
    }
}

fn apply_row_vmerge(tr: &str, modes: &[Option<&str>]) -> String {
    let mut out = String::with_capacity(tr.len());
    let mut pos = 0usize;
    let mut cell_idx = 0usize;

    while pos < tr.len() {
        if let Some(rel) = find_next_open_tag(&tr[pos..], "w:tc") {
            let abs_start = pos + rel;
            out.push_str(&tr[pos..abs_start]);
            if let Some(abs_end) = find_balanced_element_end(tr, abs_start, "w:tc") {
                let cell = &tr[abs_start..abs_end];
                if let Some(Some(mode)) = modes.get(cell_idx) {
                    out.push_str(&set_cell_vmerge(cell, mode));
                } else {
                    out.push_str(cell);
                }
                cell_idx += 1;
                pos = abs_end;
                continue;
            }
        }
        out.push_str(&tr[pos..]);
        break;
    }
    out
}

fn strip_row_vmerge(tr: &str) -> String {
    let mut out = String::with_capacity(tr.len());
    let mut pos = 0usize;
    while pos < tr.len() {
        if let Some(rel) = find_next_open_tag(&tr[pos..], "w:tc") {
            let abs_start = pos + rel;
            out.push_str(&tr[pos..abs_start]);
            if let Some(abs_end) = find_balanced_element_end(tr, abs_start, "w:tc") {
                out.push_str(&set_cell_vmerge(&tr[abs_start..abs_end], "none"));
                pos = abs_end;
                continue;
            }
        }
        out.push_str(&tr[pos..]);
        break;
    }
    out
}

fn set_cell_vmerge(tc: &str, mode: &str) -> String {
    let mut cleaned = tc.to_string();
    if let Some(s) = cleaned.find("<w:vMerge")
        && let Some(e) = find_balanced_element_end(&cleaned, s, "w:vMerge")
    {
        cleaned.replace_range(s..e, "");
    }
    if mode == "none" {
        return cleaned;
    }
    let tag = if mode == "restart" {
        "<w:vMerge w:val=\"restart\"/>"
    } else {
        "<w:vMerge/>"
    };
    if let Some(pr_close) = cleaned.find("</w:tcPr>") {
        cleaned.insert_str(pr_close, tag);
    } else if let Some(open_end) = cleaned.find('>') {
        cleaned.insert_str(open_end + 1, &format!("<w:tcPr>{tag}</w:tcPr>"));
    }
    cleaned
}

fn replace_cell_text(tc: &str, new_text: &str) -> String {
    if tc.contains("<w:drawing") || tc.contains("<w:pict") {
        return tc.to_string();
    }

    let open_end = match tc.find('>') {
        Some(i) => i + 1,
        None => return tc.to_string(),
    };
    let Some(close_start) = tc.rfind("</w:tc>") else {
        return tc.to_string();
    };

    let mut tc_pr = String::new();
    if let Some(pr_rel) = tc[open_end..close_start].find("<w:tcPr") {
        let pr_start = open_end + pr_rel;
        if let Some(pr_end) = find_balanced_element_end(tc, pr_start, "w:tcPr") {
            tc_pr = tc[pr_start..pr_end].to_string();
        }
    }

    let first_p = find_next_open_tag(&tc[open_end..close_start], "w:p").and_then(|rel| {
        let p_start = open_end + rel;
        find_balanced_element_end(tc, p_start, "w:p").map(|p_end| &tc[p_start..p_end])
    });

    let p_xml = match first_p {
        Some(p) => replace_paragraph_text(p, new_text),
        None => para(new_text),
    };

    format!("{}{tc_pr}{p_xml}</w:tc>", &tc[..open_end])
}

fn replace_paragraph_text(p_xml: &str, new_text: &str) -> String {
    let open_end = match p_xml.find('>') {
        Some(i) => i + 1,
        None => return p_xml.to_string(),
    };
    let Some(close_start) = p_xml.rfind("</w:p>") else {
        return p_xml.to_string();
    };

    let mut p_pr = String::new();
    if let Some(rel) = p_xml[open_end..close_start].find("<w:pPr") {
        let s = open_end + rel;
        if let Some(e) = find_balanced_element_end(p_xml, s, "w:pPr") {
            p_pr = p_xml[s..e].to_string();
        }
    }

    let mut r_pr = String::new();
    if let Some(rel) = p_xml[open_end..close_start].find("<w:rPr") {
        let s = open_end + rel;
        if let Some(e) = find_balanced_element_end(p_xml, s, "w:rPr") {
            r_pr = p_xml[s..e].to_string();
        }
    }

    let mut runs = String::new();
    let lines: Vec<&str> = new_text.split('\n').collect();
    for (idx, line) in lines.iter().enumerate() {
        if idx > 0 {
            runs.push_str(&format!("<w:r>{r_pr}<w:br/></w:r>"));
        }
        runs.push_str(&format!(
            "<w:r>{r_pr}<w:t xml:space=\"preserve\">{}</w:t></w:r>",
            xml_escape(line)
        ));
    }

    format!("{}{p_pr}{runs}</w:p>", &p_xml[..open_end])
}

fn find_balanced_element_end(xml: &str, start: usize, tag: &str) -> Option<usize> {
    let close_tag = format!("</{tag}>");

    let tag_end_bracket = xml[start..].find('>')? + start;
    if xml[start..tag_end_bracket].ends_with('/') {
        return Some(tag_end_bracket + 1);
    }

    let mut depth = 1usize;
    let mut pos = tag_end_bracket + 1;

    while pos < xml.len() {
        let rest = &xml[pos..];
        let next_open = find_next_open_tag(rest, tag);
        let next_close = rest.find(&close_tag);

        match (next_open, next_close) {
            (Some(o), Some(c)) if o < c => {
                let abs_o = pos + o;
                let end_b = xml[abs_o..].find('>')? + abs_o;
                if !xml[abs_o..end_b].ends_with('/') {
                    depth += 1;
                }
                pos = end_b + 1;
            }
            (_, Some(c)) => {
                depth -= 1;
                let abs_end = pos + c + close_tag.len();
                if depth == 0 {
                    return Some(abs_end);
                }
                pos = abs_end;
            }
            _ => return None,
        }
    }
    None
}

fn clean_bahan_kajian_text(raw: &str) -> String {
    raw.lines()
        .map(|line| {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("• ") {
                format!("• {}", crate::services::web_search::sanitize_search_title(rest))
            } else if trimmed.is_empty() {
                String::new()
            } else {
                crate::services::web_search::sanitize_search_title(trimmed)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn find_next_open_tag(haystack: &str, tag: &str) -> Option<usize> {
    let pat = format!("<{tag}");
    let mut pos = 0usize;
    while let Some(rel) = haystack[pos..].find(&pat) {
        let abs = pos + rel;
        if is_tag_boundary(&haystack[abs + pat.len()..]) {
            return Some(abs);
        }
        pos = abs + pat.len();
    }
    None
}

fn is_tag_boundary(after_name: &str) -> bool {
    matches!(
        after_name.as_bytes().first(),
        Some(b' ' | b'>' | b'/' | b'\n' | b'\r' | b'\t')
    )
}

fn extract_all_text(xml_chunk: &str) -> String {
    let mut out = String::new();
    let mut pos = 0usize;
    while let Some(rel) = xml_chunk[pos..].find("<w:t") {
        let abs = pos + rel;
        if !is_tag_boundary(&xml_chunk[abs + 4..]) {
            pos = abs + 4;
            continue;
        }
        let Some(gt) = xml_chunk[abs..].find('>') else {
            break;
        };
        let content_start = abs + gt + 1;
        if xml_chunk[abs..content_start].ends_with("/>") {
            pos = content_start;
            continue;
        }
        let Some(end_rel) = xml_chunk[content_start..].find("</w:t>") else {
            break;
        };
        let txt = &xml_chunk[content_start..content_start + end_rel];
        out.push_str(&xml_unescape(txt));
        pos = content_start + end_rel + 6;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn xml_unescape(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

fn build_docx_zip(body_xml: &str) -> Result<Vec<u8>, String> {
    let mut buf = Cursor::new(Vec::new());
    let mut zip = ZipWriter::new(&mut buf);
    let opts = SimpleFileOptions::default();

    zip.start_file("[Content_Types].xml", opts).map_err(|e| e.to_string())?;
    zip.write_all(CONTENT_TYPES_XML.as_bytes()).map_err(|e| e.to_string())?;

    zip.start_file("_rels/.rels", opts).map_err(|e| e.to_string())?;
    zip.write_all(RELS_XML.as_bytes()).map_err(|e| e.to_string())?;

    zip.start_file("word/document.xml", opts).map_err(|e| e.to_string())?;
    let document_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    {body_xml}
    <w:sectPr>
      <w:pgSz w:w="16838" w:h="11906" w:orient="landscape"/>
      <w:pgMar w:top="720" w:right="720" w:bottom="720" w:left="720"/>
    </w:sectPr>
  </w:body>
</w:document>"#
    );
    zip.write_all(document_xml.as_bytes()).map_err(|e| e.to_string())?;

    zip.finish().map_err(|e| e.to_string())?;
    Ok(buf.into_inner())
}

fn value_to_string(v: Option<&serde_json::Value>) -> String {
    match v {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        Some(serde_json::Value::Bool(b)) => b.to_string(),
        Some(other) => other.to_string(),
        None => String::new(),
    }
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn para(text: &str) -> String {
    format!(
        "<w:p><w:r><w:rPr><w:sz w:val=\"20\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
        xml_escape(text)
    )
}

fn heading(text: &str) -> String {
    format!(
        "<w:p><w:pPr><w:spacing w:before=\"160\" w:after=\"80\"/></w:pPr><w:r><w:rPr><w:b/><w:color w:val=\"1E3A8A\"/><w:sz w:val=\"24\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
        xml_escape(text)
    )
}

fn para_center(text: &str, sz: u32) -> String {
    format!(
        "<w:p><w:pPr><w:jc w:val=\"center\"/></w:pPr><w:r><w:rPr><w:sz w:val=\"{sz}\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
        xml_escape(text)
    )
}

fn para_center_bold(text: &str, sz: u32) -> String {
    format!(
        "<w:p><w:pPr><w:jc w:val=\"center\"/></w:pPr><w:r><w:rPr><w:b/><w:sz w:val=\"{sz}\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
        xml_escape(text)
    )
}

fn table(widths: &[u32], rows: &[Vec<String>], header_row: bool) -> String {
    let mut out = String::from(
        r#"<w:tbl><w:tblPr><w:tblW w:w="15300" w:type="dxa"/><w:tblBorders><w:top w:val="single" w:sz="4" w:color="CBD5E1"/><w:left w:val="single" w:sz="4" w:color="CBD5E1"/><w:bottom w:val="single" w:sz="4" w:color="CBD5E1"/><w:right w:val="single" w:sz="4" w:color="CBD5E1"/><w:insideH w:val="single" w:sz="4" w:color="CBD5E1"/><w:insideV w:val="single" w:sz="4" w:color="CBD5E1"/></w:tblBorders></w:tblPr>"#,
    );

    for (r_idx, row) in rows.iter().enumerate() {
        out.push_str("<w:tr>");
        for (c_idx, cell) in row.iter().enumerate() {
            let w = widths.get(c_idx).copied().unwrap_or(2000);
            let is_hdr = header_row && r_idx == 0;
            let shading = if is_hdr {
                r#"<w:shd w:val="clear" w:fill="E2E8F0"/>"#
            } else {
                ""
            };
            let run = if is_hdr {
                format!(
                    "<w:r><w:rPr><w:b/><w:sz w:val=\"18\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>",
                    xml_escape(cell)
                )
            } else {
                format!(
                    "<w:r><w:rPr><w:sz w:val=\"18\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>",
                    xml_escape(cell)
                )
            };
            out.push_str(&format!(
                "<w:tc><w:tcPr><w:tcW w:w=\"{w}\" w:type=\"dxa\"/>{shading}</w:tcPr><w:p>{run}</w:p></w:tc>"
            ));
        }
        out.push_str("</w:tr>");
    }

    out.push_str("</w:tbl>");
    out
}

const CONTENT_TYPES_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>"#;

const RELS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#;
