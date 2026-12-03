use std::io::{Cursor, Read};

use quick_xml::Reader;
use quick_xml::events::Event;
use serde::{Deserialize, Serialize};
use zip::ZipArchive;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedTable {
    pub index: usize,
    pub rows: usize,
    pub cols: usize,
    pub headers: Vec<String>,
    pub kind: String,
    pub title: Option<String>,
    pub sample_rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CoverAnalysis {
    pub has_cover_page: bool,
    pub has_cover_table: bool,
    pub cover_lines: Vec<String>,
    pub detected_institusi: Option<String>,
    pub detected_jurusan: Option<String>,
    pub detected_prodi: Option<String>,
    pub detected_mk_title: Option<String>,
    pub detected_penyusun: Option<String>,
    pub detected_tahun: Option<String>,
    pub required_cover_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateFieldSpec {
    pub key: String,
    pub label: String,
    pub source: String,
    pub required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplatePenilaianSpec {
    pub kategori: String,
    pub bentuk_penilaian: String,
    pub komponen: String,
    pub bobot_persen: f64,
    pub keterangan: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateRubricSpec {
    pub tipe: String,
    pub judul: String,
    pub teknik_penilaian: String,
    pub columns: Vec<String>,
    pub default_items: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzedTemplate {
    pub semester_type: String,
    pub evaluation_mode: String,
    pub has_cover_page: bool,
    pub has_rubrik_sikap: bool,
    pub has_kisi_soal: bool,
    pub has_rubrik_praktikum: bool,
    pub has_komponen_checklist: bool,
    pub weekly_columns: Vec<String>,
    pub sections: Vec<String>,
    pub headings: Vec<String>,
    pub cover_analysis: CoverAnalysis,
    pub required_fields: Vec<TemplateFieldSpec>,
    pub default_penilaians: Vec<TemplatePenilaianSpec>,
    pub rubric_specs: Vec<TemplateRubricSpec>,
    pub tables: Vec<DetectedTable>,
}

enum DocBlock {
    Para(String),
    Table(Vec<Vec<String>>),
}

/// Analyzes a `.docx` file's cover, headings, and all OOXML tables to infer its complete
/// RPS structure, input fields, default evaluation components, and rubric tables.
pub fn analyze_docx(bytes: &[u8]) -> Result<AnalyzedTemplate, String> {
    let cursor = Cursor::new(bytes);
    let mut archive = ZipArchive::new(cursor).map_err(|e| format!("Gagal membuka file DOCX: {e}"))?;

    let mut xml_bytes = Vec::new();
    archive
        .by_name("word/document.xml")
        .map_err(|e| format!("File DOCX tidak valid (word/document.xml tidak ditemukan): {e}"))?
        .read_to_end(&mut xml_bytes)
        .map_err(|e| format!("Gagal membaca word/document.xml: {e}"))?;

    let xml = String::from_utf8_lossy(&xml_bytes);
    let blocks = parse_document_blocks(&xml)?;

    let mut headings = Vec::new();
    let mut cover_lines = Vec::new();
    let mut seen_main_table = false;
    let mut has_cover_table = false;
    let mut tables = Vec::new();
    let mut has_rubrik_sikap = false;
    let mut has_kisi_soal = false;
    let mut has_rubrik_praktikum = false;
    let mut has_komponen_checklist = false;
    let mut has_formatif_sumatif = false;
    let mut weekly_columns = Vec::new();
    let mut default_penilaians = Vec::new();
    let mut rubric_specs = Vec::new();

    let mut recent_paras: Vec<String> = Vec::new();
    let mut table_idx = 0usize;

    for block in blocks {
        match block {
            DocBlock::Para(text) => {
                headings.push(text.clone());
                if !seen_main_table {
                    cover_lines.push(text.clone());
                }
                recent_paras.push(text);
                if recent_paras.len() > 4 {
                    recent_paras.remove(0);
                }
            }
            DocBlock::Table(rows) => {
                let row_count = rows.len();
                let col_count = rows.iter().map(Vec::len).max().unwrap_or(0);
                let headers = rows.first().cloned().unwrap_or_default();
                let all_text = rows
                    .iter()
                    .flat_map(|r| r.iter())
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .to_lowercase();
                let header_joined = headers.join(" ").to_lowercase();
                let recent_ctx = recent_paras.join(" ").to_lowercase();

                if !seen_main_table
                    && row_count <= 3
                    && all_text.contains("program studi")
                    && all_text.contains("jurusan")
                {
                    has_cover_table = true;
                    for r in &rows {
                        for c in r {
                            if !c.is_empty() {
                                cover_lines.push(c.clone());
                            }
                        }
                    }
                    tables.push(DetectedTable {
                        index: table_idx,
                        rows: row_count,
                        cols: col_count,
                        headers,
                        kind: "cover_prodi_jurusan".to_string(),
                        title: Some("Cover Prodi & Jurusan".to_string()),
                        sample_rows: rows.into_iter().take(4).collect(),
                    });
                    table_idx += 1;
                    recent_paras.clear();
                    continue;
                }

                let is_identity = all_text.contains("nama mata kuliah") && all_text.contains("capaian pembelajaran");
                if is_identity {
                    seen_main_table = true;
                }

                let kind = if header_joined.contains("minggu") && header_joined.contains("bahan kajian") {
                    weekly_columns = headers.clone();
                    "rencana_mingguan".to_string()
                } else if is_identity && all_text.contains("komposisi penilaian") {
                    has_formatif_sumatif = true;
                    if default_penilaians.is_empty() {
                        default_penilaians = extract_formatif_penilaians(&rows);
                    }
                    "identitas_dan_komposisi".to_string()
                } else if is_identity {
                    "identitas_rps".to_string()
                } else if header_joined.contains("no soal") && header_joined.contains("kisi-kisi") {
                    has_kisi_soal = true;
                    let (tipe, judul) = infer_kisi_type(&recent_paras);
                    let teknik = extract_teknik(&recent_paras);
                    rubric_specs.push(extract_kisi_spec(&tipe, &judul, &teknik, &rows));
                    "kisi_kisi_soal".to_string()
                } else if (recent_ctx.contains("penilaian sikap")
                    || (all_text.contains("kehadiran") && all_text.contains("keaktifan")))
                    && header_joined.contains("komponen")
                    && !header_joined.contains("cpmk")
                {
                    has_rubrik_sikap = true;
                    let teknik = extract_teknik(&recent_paras);
                    rubric_specs.push(extract_sikap_spec(&teknik, &rows));
                    "rubrik_sikap".to_string()
                } else if all_text.contains("aktivitas partisipatif")
                    && header_joined.contains("komponen penilaian")
                    && !header_joined.contains("bobot")
                {
                    has_komponen_checklist = true;
                    "komponen_checklist".to_string()
                } else if header_joined.contains("komponen penilaian") && header_joined.contains("bobot") {
                    if default_penilaians.is_empty() {
                        default_penilaians = extract_pjbl_penilaians(&rows);
                    }
                    "komponen_penilaian_pjbl".to_string()
                } else if all_text.contains("deskripsi kerja")
                    || all_text.contains("deskripsi laporan")
                    || all_text.contains("deskripsi keterampilan")
                {
                    has_rubrik_praktikum = true;
                    let (tipe, judul) = infer_praktikum_type(&recent_paras, &all_text);
                    let teknik = extract_teknik(&recent_paras);
                    rubric_specs.push(extract_praktikum_spec(&tipe, &judul, &teknik, &rows));
                    "rubrik_praktikum".to_string()
                } else {
                    "tabel_pendukung".to_string()
                };

                let title = recent_paras.last().cloned();
                let sample_rows = rows.into_iter().take(6).collect();
                tables.push(DetectedTable {
                    index: table_idx,
                    rows: row_count,
                    cols: col_count,
                    headers,
                    kind,
                    title,
                    sample_rows,
                });
                table_idx += 1;
                recent_paras.clear();
            }
        }
    }

    let heading_text = headings.join(" ").to_lowercase();
    if heading_text.contains("penilaian sikap") {
        has_rubrik_sikap = true;
    }
    if heading_text.contains("penilaian uts") || heading_text.contains("penilaian uas") {
        has_kisi_soal = true;
    }
    if heading_text.contains("penilaian kerja") || heading_text.contains("penilaian laporan") {
        has_rubrik_praktikum = true;
    }

    let evaluation_mode = if has_formatif_sumatif || has_kisi_soal || has_rubrik_praktikum {
        "formatif_sumatif".to_string()
    } else {
        "pjbl_komponen".to_string()
    };

    let semester_type = if evaluation_mode == "pjbl_komponen" {
        "ganjil".to_string()
    } else {
        "genap".to_string()
    };

    let cover_analysis = build_cover_analysis(&cover_lines, has_cover_table);

    let mut sections = vec![
        "cover_rps".to_string(),
        "identitas_mk".to_string(),
        "otorisasi".to_string(),
        "cpl_cpmk".to_string(),
        "sub_cpmk".to_string(),
        "komponen_penilaian".to_string(),
        "rencana_mingguan".to_string(),
    ];
    if has_komponen_checklist {
        sections.push("checklist_komponen_cpmk".to_string());
    }
    if has_rubrik_sikap {
        sections.push("rubrik_sikap".to_string());
    }
    if has_kisi_soal {
        sections.push("kisi_kisi_soal".to_string());
    }
    if has_rubrik_praktikum {
        sections.push("rubrik_praktikum".to_string());
    }

    if weekly_columns.is_empty() {
        weekly_columns = vec![
            "Minggu Ke".into(),
            "Kemampuan Akhir (Sub-CPMK)".into(),
            "Bahan Kajian".into(),
            "Bentuk, Kegiatan, Metode, dan Modalitas Pembelajaran".into(),
            "Alokasi Waktu".into(),
            "Pengalaman Belajar".into(),
            "Kriteria Penilaian".into(),
            "Indikator Penilaian".into(),
            "Bobot Penilaian".into(),
            "Referensi".into(),
        ];
    }

    if default_penilaians.is_empty() {
        default_penilaians = fallback_penilaians(&evaluation_mode);
    }

    let required_fields = build_required_fields(&cover_analysis, &evaluation_mode, &rubric_specs, &tables);

    Ok(AnalyzedTemplate {
        semester_type,
        evaluation_mode,
        has_cover_page: cover_analysis.has_cover_page,
        has_rubrik_sikap,
        has_kisi_soal,
        has_rubrik_praktikum,
        has_komponen_checklist,
        weekly_columns,
        sections,
        headings: headings.into_iter().take(24).collect(),
        cover_analysis,
        required_fields,
        default_penilaians,
        rubric_specs,
        tables,
    })
}

fn build_cover_analysis(cover_lines: &[String], has_cover_table: bool) -> CoverAnalysis {
    let mut analysis = CoverAnalysis {
        has_cover_page: !cover_lines.is_empty(),
        has_cover_table,
        cover_lines: cover_lines.iter().take(15).cloned().collect(),
        ..Default::default()
    };

    let mut expect_mk = false;
    let mut expect_oleh = false;

    for line in cover_lines {
        let trimmed = line.trim();
        let lower = trimmed.to_lowercase();

        if lower.contains("politeknik") || lower.contains("universitas") || lower.contains("institut") {
            analysis.detected_institusi.get_or_insert_with(|| trimmed.to_string());
        }
        if lower.starts_with("jurusan ") {
            analysis.detected_jurusan.get_or_insert_with(|| trimmed.to_string());
        }
        if lower.contains("program studi") || lower.contains("teknologi rekayasa") {
            analysis.detected_prodi.get_or_insert_with(|| trimmed.to_string());
        }

        if let Some(rest) = lower.strip_prefix("rencana pembelajaran semester (rps) mata kuliah") {
            let suffix = trimmed[trimmed.len() - rest.len()..].trim();
            if !suffix.is_empty() {
                analysis.detected_mk_title = Some(suffix.to_string());
            }
        } else if lower == "mata kuliah" {
            expect_mk = true;
            continue;
        } else if expect_mk && !trimmed.is_empty() {
            analysis.detected_mk_title = Some(trimmed.to_string());
            expect_mk = false;
        }

        if lower.starts_with("tim penyusun rps:") {
            let penyusun = trimmed.split_once(':').map(|(_, v)| v.trim()).unwrap_or("");
            if !penyusun.is_empty() {
                analysis.detected_penyusun = Some(penyusun.to_string());
            }
        } else if lower == "oleh" {
            expect_oleh = true;
            continue;
        } else if expect_oleh && !trimmed.is_empty() {
            analysis.detected_penyusun = Some(trimmed.to_string());
            expect_oleh = false;
        }

        if trimmed.len() == 4 && trimmed.chars().all(|c| c.is_ascii_digit()) {
            analysis.detected_tahun = Some(trimmed.to_string());
        }
    }

    let mut req = vec![
        "nama_mk".to_string(),
        "prodi".to_string(),
        "institusi".to_string(),
        "penyusun_rps".to_string(),
        "tahun_cover".to_string(),
    ];
    if analysis.detected_jurusan.is_some() || has_cover_table {
        req.push("jurusan".to_string());
    }
    analysis.required_cover_fields = req;
    analysis
}

fn build_required_fields(
    cover: &CoverAnalysis,
    evaluation_mode: &str,
    rubrics: &[TemplateRubricSpec],
    tables: &[DetectedTable],
) -> Vec<TemplateFieldSpec> {
    let mut fields = vec![
        TemplateFieldSpec {
            key: "penyusun_rps".into(),
            label: if cover.has_cover_table {
                "Penyusun RPS (Cover 'Oleh' & Pengesahan)".into()
            } else {
                "Tim Penyusun RPS (Cover & Pengesahan)".into()
            },
            source: "cover".into(),
            required: true,
        },
        TemplateFieldSpec {
            key: "tahun_cover".into(),
            label: "Tahun Cover RPS".into(),
            source: "cover".into(),
            required: true,
        },
        TemplateFieldSpec {
            key: "revisi_ke".into(),
            label: "Nomor Revisi (00 / 01)".into(),
            source: "identitas".into(),
            required: true,
        },
        TemplateFieldSpec {
            key: "tanggal_pengesahan".into(),
            label: "Tanggal Pengesahan".into(),
            source: "identitas".into(),
            required: true,
        },
        TemplateFieldSpec {
            key: "koordinator_mk".into(),
            label: "Koordinator Mata Kuliah".into(),
            source: "identitas".into(),
            required: true,
        },
        TemplateFieldSpec {
            key: "dosen_pengampu".into(),
            label: "Dosen Pengampu".into(),
            source: "identitas".into(),
            required: true,
        },
        TemplateFieldSpec {
            key: "koordinator_prodi".into(),
            label: "Koordinator Program Studi".into(),
            source: "identitas".into(),
            required: true,
        },
        TemplateFieldSpec {
            key: "deskripsi_mk".into(),
            label: "Deskripsi Singkat Mata Kuliah".into(),
            source: "identitas".into(),
            required: true,
        },
        TemplateFieldSpec {
            key: "tujuan_mk".into(),
            label: "Tujuan Mata Kuliah".into(),
            source: "identitas".into(),
            required: true,
        },
        TemplateFieldSpec {
            key: "pustaka_utama".into(),
            label: "Daftar Pustaka / Referensi Utama".into(),
            source: "identitas".into(),
            required: true,
        },
        TemplateFieldSpec {
            key: "media_pembelajaran".into(),
            label: "Media / Perangkat Pembelajaran".into(),
            source: "identitas".into(),
            required: false,
        },
        TemplateFieldSpec {
            key: "cpl_cpmk_sub".into(),
            label: "Pemetaan CPL, CPMK & Sub-CPMK".into(),
            source: "identitas".into(),
            required: true,
        },
        TemplateFieldSpec {
            key: "rencana_mingguan".into(),
            label: format!(
                "Tabel Rencana Pembelajaran Mingguan ({} kolom)",
                tables
                    .iter()
                    .find(|t| t.kind == "rencana_mingguan")
                    .map(|t| t.cols)
                    .unwrap_or(10)
            ),
            source: "mingguan".into(),
            required: true,
        },
        TemplateFieldSpec {
            key: "komposisi_penilaian".into(),
            label: if evaluation_mode == "pjbl_komponen" {
                "Komponen Penilaian PjBL & Kognitif (Total 100%)".into()
            } else {
                "Komposisi Penilaian Kuliah & Praktik Formatif/Sumatif (Total 100%)".into()
            },
            source: "penilaian".into(),
            required: true,
        },
    ];

    for rb in rubrics {
        fields.push(TemplateFieldSpec {
            key: format!("rubrik_{}", rb.tipe),
            label: format!("Lampiran: {}", rb.judul),
            source: "rubrik".into(),
            required: true,
        });
    }

    fields
}

fn extract_formatif_penilaians(rows: &[Vec<String>]) -> Vec<TemplatePenilaianSpec> {
    let mut out = Vec::new();
    let mut in_section = false;
    let mut cur_kat = String::new();
    let mut cur_bentuk = String::new();
    let mut cur_ket = String::new();

    for r in rows {
        let joined = r.join(" ").to_lowercase();
        if joined.contains("bentuk pembelajaran") && joined.contains("komponen yang dinilai") {
            in_section = true;
            continue;
        }
        if !in_section {
            continue;
        }
        if joined.starts_with("total") || joined.contains("daftar pustaka") {
            break;
        }
        if r.len() >= 4 {
            let kat = r[0].trim();
            let bentuk = r[1].trim();
            let komp = r[2].trim();
            let bobot_str = r[3].replace('%', "").trim().replace(',', ".");
            let ket = r.get(4).map(|s| s.trim()).unwrap_or("");
            if !kat.is_empty() {
                cur_kat = kat.to_string();
            }
            if !bentuk.is_empty() {
                cur_bentuk = bentuk.to_string();
            }
            if !ket.is_empty() {
                cur_ket = ket.to_string();
            }
            let bobot = bobot_str.parse::<f64>().unwrap_or(0.0);
            if !komp.is_empty() && bobot > 0.0 {
                out.push(TemplatePenilaianSpec {
                    kategori: cur_kat.clone(),
                    bentuk_penilaian: cur_bentuk.clone(),
                    komponen: komp.to_string(),
                    bobot_persen: bobot,
                    keterangan: if cur_ket.is_empty() {
                        "-".into()
                    } else {
                        cur_ket.clone()
                    },
                });
            }
        }
    }
    out
}

fn extract_pjbl_penilaians(rows: &[Vec<String>]) -> Vec<TemplatePenilaianSpec> {
    let mut out = Vec::new();
    let mut cur_kat = "Project Base Learning".to_string();
    for r in rows.iter().skip(1) {
        let joined = r.join(" ").to_lowercase();
        if joined.contains("total") {
            break;
        }
        if r.len() <= 2 {
            let cat = r.last().map(|s| s.trim()).unwrap_or("");
            if !cat.is_empty() {
                cur_kat = cat.to_string();
            }
        } else if r.len() >= 4 {
            let komp = r[1].trim();
            let bobot = r[2]
                .replace('%', "")
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .unwrap_or(0.0);
            let ket = r[3].trim();
            let bentuk = if cur_kat.to_lowercase().contains("project") {
                if komp.to_lowercase().contains("aktivitas") {
                    "Partisipasi"
                } else {
                    "Observasi"
                }
            } else if komp.to_lowercase().contains("tugas") {
                "Penugasan"
            } else {
                "Tes Tulis"
            };
            if !komp.is_empty() && bobot > 0.0 {
                out.push(TemplatePenilaianSpec {
                    kategori: cur_kat.clone(),
                    bentuk_penilaian: bentuk.to_string(),
                    komponen: komp.to_string(),
                    bobot_persen: bobot,
                    keterangan: ket.to_string(),
                });
            }
        }
    }
    out
}

fn fallback_penilaians(mode: &str) -> Vec<TemplatePenilaianSpec> {
    if mode == "pjbl_komponen" {
        vec![
            TemplatePenilaianSpec {
                kategori: "Project Base Learning".into(),
                bentuk_penilaian: "Partisipasi".into(),
                komponen: "Aktivitas Partisipatif".into(),
                bobot_persen: 30.0,
                keterangan: "Keterlibatan aktif dalam praktikum & diskusi teknis".into(),
            },
            TemplatePenilaianSpec {
                kategori: "Project Base Learning".into(),
                bentuk_penilaian: "Observasi".into(),
                komponen: "Hasil Proyek".into(),
                bobot_persen: 30.0,
                keterangan: "Implementasi proyek terintegrasi".into(),
            },
            TemplatePenilaianSpec {
                kategori: "Kognitif/Pengetahuan".into(),
                bentuk_penilaian: "Penugasan".into(),
                komponen: "Tugas".into(),
                bobot_persen: 10.0,
                keterangan: "Evaluasi tugas terstruktur".into(),
            },
            TemplatePenilaianSpec {
                kategori: "Kognitif/Pengetahuan".into(),
                bentuk_penilaian: "Tes Tulis".into(),
                komponen: "UTS".into(),
                bobot_persen: 15.0,
                keterangan: "Ujian Tengah Semester".into(),
            },
            TemplatePenilaianSpec {
                kategori: "Kognitif/Pengetahuan".into(),
                bentuk_penilaian: "Tes Tulis".into(),
                komponen: "UAS".into(),
                bobot_persen: 15.0,
                keterangan: "Ujian Akhir Semester".into(),
            },
        ]
    } else {
        vec![
            TemplatePenilaianSpec {
                kategori: "Kuliah".into(),
                bentuk_penilaian: "Formatif".into(),
                komponen: "Sikap".into(),
                bobot_persen: 5.0,
                keterangan: "-".into(),
            },
            TemplatePenilaianSpec {
                kategori: "Kuliah".into(),
                bentuk_penilaian: "Sumatif".into(),
                komponen: "Tugas".into(),
                bobot_persen: 15.0,
                keterangan: "Rata-rata skor sumatif minimal 50".into(),
            },
            TemplatePenilaianSpec {
                kategori: "Kuliah".into(),
                bentuk_penilaian: "Sumatif".into(),
                komponen: "UTS".into(),
                bobot_persen: 15.0,
                keterangan: "Rata-rata skor sumatif minimal 50".into(),
            },
            TemplatePenilaianSpec {
                kategori: "Kuliah".into(),
                bentuk_penilaian: "Sumatif".into(),
                komponen: "UAS".into(),
                bobot_persen: 15.0,
                keterangan: "Rata-rata skor sumatif minimal 50".into(),
            },
            TemplatePenilaianSpec {
                kategori: "Praktik".into(),
                bentuk_penilaian: "Formatif".into(),
                komponen: "Kerja".into(),
                bobot_persen: 25.0,
                keterangan: "-".into(),
            },
            TemplatePenilaianSpec {
                kategori: "Praktik".into(),
                bentuk_penilaian: "Formatif".into(),
                komponen: "Laporan Praktikum".into(),
                bobot_persen: 5.0,
                keterangan: "-".into(),
            },
            TemplatePenilaianSpec {
                kategori: "Praktik".into(),
                bentuk_penilaian: "Sumatif".into(),
                komponen: "UTS Praktikum".into(),
                bobot_persen: 10.0,
                keterangan: "Rata-rata skor sumatif minimal 50".into(),
            },
            TemplatePenilaianSpec {
                kategori: "Praktik".into(),
                bentuk_penilaian: "Sumatif".into(),
                komponen: "UAS Praktikum".into(),
                bobot_persen: 10.0,
                keterangan: "Rata-rata skor sumatif minimal 50".into(),
            },
        ]
    }
}

fn infer_kisi_type(recent_paras: &[String]) -> (String, String) {
    for p in recent_paras.iter().rev() {
        let l = p.to_lowercase();
        if l.contains("penilaian tugas") {
            return ("tugas".into(), "Kisi-Kisi Penilaian Tugas".into());
        }
        if l.contains("penilaian uas") {
            return ("uas".into(), "Kisi-Kisi Penilaian UAS".into());
        }
        if l.contains("penilaian uts") {
            return ("uts".into(), "Kisi-Kisi Penilaian UTS".into());
        }
    }
    ("uts".into(), "Kisi-Kisi Penilaian UTS".into())
}

fn infer_praktikum_type(recent_paras: &[String], all_text: &str) -> (String, String) {
    if all_text.contains("deskripsi keterampilan") {
        return ("ujian_praktikum".into(), "Rubrik Penilaian Ujian Praktikum".into());
    }
    if all_text.contains("deskripsi laporan") {
        return ("laporan_praktikum".into(), "Rubrik Penilaian Laporan Praktikum".into());
    }
    if all_text.contains("deskripsi kerja") {
        return ("kerja_praktikum".into(), "Rubrik Penilaian Kerja Praktikum".into());
    }
    for p in recent_paras.iter().rev() {
        let l = p.to_lowercase();
        if l.contains("ujian praktikum") {
            return ("ujian_praktikum".into(), "Rubrik Penilaian Ujian Praktikum".into());
        }
        if l.contains("laporan") {
            return ("laporan_praktikum".into(), "Rubrik Penilaian Laporan Praktikum".into());
        }
    }
    ("kerja_praktikum".into(), "Rubrik Penilaian Kerja Praktikum".into())
}

fn extract_teknik(recent_paras: &[String]) -> String {
    for p in recent_paras.iter().rev() {
        if let Some((_, v)) = p.split_once("Teknik Penilaian:") {
            return v.trim().to_string();
        }
    }
    "Observasi & Tes".into()
}

fn extract_kisi_spec(tipe: &str, judul: &str, teknik: &str, rows: &[Vec<String>]) -> TemplateRubricSpec {
    let cols = rows.first().cloned().unwrap_or_else(|| {
        vec![
            "No Soal".into(),
            "Kisi-kisi Soal".into(),
            "Pokok Bahasan".into(),
            "Sub-CPMK".into(),
            "Panduan Skoring".into(),
            "Skor".into(),
        ]
    });
    let items = rows
        .iter()
        .skip(1)
        .filter(|r| r.len() >= 5)
        .map(|r| {
            serde_json::json!({
                "No Soal": r.first().cloned().unwrap_or_default(),
                "Kisi-kisi Soal": r.get(1).cloned().unwrap_or_default(),
                "Pokok Bahasan": r.get(2).cloned().unwrap_or_default(),
                "Sub-CPMK": r.get(3).cloned().unwrap_or_default(),
                "Panduan Skoring": r.get(4).cloned().unwrap_or_default(),
                "Skor": r.get(5).cloned().unwrap_or_else(|| "0".into()),
            })
        })
        .collect();

    TemplateRubricSpec {
        tipe: tipe.to_string(),
        judul: judul.to_string(),
        teknik_penilaian: teknik.to_string(),
        columns: cols,
        default_items: items,
    }
}

fn extract_sikap_spec(teknik: &str, rows: &[Vec<String>]) -> TemplateRubricSpec {
    let mut items = Vec::new();
    for r in rows {
        if r.len() >= 2
            && r[0].contains(' ')
            && (r[1].contains('–') || r[1].contains('-'))
            && r[0] != "Deskripsi Keaktifan"
        {
            items.push(serde_json::json!({
                "Deskripsi Keaktifan": r[0],
                "Skor": r[1],
            }));
        }
    }
    TemplateRubricSpec {
        tipe: "sikap".into(),
        judul: "Rubrik Penilaian Sikap (Kehadiran 50% & Keaktifan 50%)".into(),
        teknik_penilaian: teknik.to_string(),
        columns: vec!["Deskripsi Keaktifan".into(), "Skor".into()],
        default_items: items,
    }
}

fn extract_praktikum_spec(tipe: &str, judul: &str, teknik: &str, rows: &[Vec<String>]) -> TemplateRubricSpec {
    let cols = rows
        .first()
        .cloned()
        .unwrap_or_else(|| vec!["Deskripsi".into(), "Skor".into()]);
    let key0 = cols.first().cloned().unwrap_or_else(|| "Deskripsi".into());
    let key1 = cols.get(1).cloned().unwrap_or_else(|| "Skor".into());
    let items = rows
        .iter()
        .skip(1)
        .filter(|r| r.len() >= 2)
        .map(|r| {
            let mut map = serde_json::Map::new();
            map.insert(key0.clone(), serde_json::Value::String(r[0].clone()));
            map.insert(key1.clone(), serde_json::Value::String(r[1].clone()));
            serde_json::Value::Object(map)
        })
        .collect();

    TemplateRubricSpec {
        tipe: tipe.to_string(),
        judul: judul.to_string(),
        teknik_penilaian: teknik.to_string(),
        columns: cols,
        default_items: items,
    }
}

fn parse_document_blocks(xml: &str) -> Result<Vec<DocBlock>, String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut blocks = Vec::new();
    let mut tbl_depth = 0usize;
    let mut current_table: Vec<Vec<String>> = Vec::new();
    let mut current_row: Vec<String> = Vec::new();
    let mut current_cell = String::new();
    let mut in_cell = false;
    let mut in_top_para = false;
    let mut top_para_text = String::new();
    let mut in_t = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                let qname = e.name();
                let name = local_name(qname.as_ref());
                match name {
                    "tbl" => {
                        if tbl_depth == 0 {
                            current_table = Vec::new();
                        }
                        tbl_depth += 1;
                    }
                    "tr" if tbl_depth == 1 => {
                        current_row = Vec::new();
                    }
                    "tc" if tbl_depth == 1 => {
                        current_cell = String::new();
                        in_cell = true;
                    }
                    "p" if tbl_depth == 0 => {
                        in_top_para = true;
                        top_para_text = String::new();
                    }
                    "t" => {
                        in_t = true;
                    }
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => {
                let qname = e.name();
                let name = local_name(qname.as_ref());
                match name {
                    "t" => {
                        in_t = false;
                    }
                    "p" => {
                        if in_cell && !current_cell.is_empty() && !current_cell.ends_with(' ') {
                            current_cell.push(' ');
                        }
                        if in_top_para && tbl_depth == 0 {
                            let cleaned = normalize_spaces(&top_para_text);
                            if !cleaned.is_empty() {
                                blocks.push(DocBlock::Para(cleaned));
                            }
                            in_top_para = false;
                        }
                    }
                    "tc" if tbl_depth == 1 => {
                        current_row.push(normalize_spaces(&current_cell));
                        in_cell = false;
                    }
                    "tr" if tbl_depth == 1 => {
                        if current_row.iter().any(|c| !c.is_empty()) {
                            current_table.push(std::mem::take(&mut current_row));
                        }
                    }
                    "tbl" => {
                        if tbl_depth == 1 && !current_table.is_empty() {
                            blocks.push(DocBlock::Table(std::mem::take(&mut current_table)));
                        }
                        tbl_depth = tbl_depth.saturating_sub(1);
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(e)) => {
                if in_t {
                    let decoded = e.as_ref();
                    if in_cell {
                        current_cell.push_str(decoded);
                    } else if in_top_para {
                        top_para_text.push_str(decoded);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("XML DOCX tidak valid: {e}")),
            _ => {}
        }
    }

    Ok(blocks)
}

fn local_name(full: &str) -> &str {
    match full.split_once(':') {
        Some((_, local)) => local,
        None => full,
    }
}

fn normalize_spaces(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OldRpsWeek {
    pub minggu_ke: String,
    pub is_ujian: bool,
    pub kemampuan_akhir: String,
    pub bahan_kajian: String,
    pub metode_pembelajaran: String,
    pub alokasi_waktu: String,
    pub referensi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OldRpsExtracted {
    pub mk_nama: Option<String>,
    pub deskripsi_mk: Option<String>,
    pub tujuan_mk: Option<String>,
    pub pustaka_utama: Option<String>,
    pub pustaka_pendukung: Option<String>,
    pub penyusun_rps: Option<String>,
    pub koordinator_mk: Option<String>,
    pub dosen_pengampu: Option<String>,
    pub koordinator_prodi: Option<String>,
    pub weeks: Vec<OldRpsWeek>,
    pub unique_bahan_kajians: Vec<String>,
}

/// Extracts weekly `Bahan Kajian`, Sub-CPMK, and identity metadata from an uploaded old `.docx` RPS
/// so lecturers can preview old `Bahan Kajian` and strengthen newly generated RPS documents.
pub fn extract_old_rps_content(bytes: &[u8]) -> Result<OldRpsExtracted, String> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|e| format!("Gagal membuka file DOCX: {e}"))?;
    let mut xml_bytes = Vec::new();
    archive
        .by_name("word/document.xml")
        .map_err(|e| format!("word/document.xml tidak ditemukan: {e}"))?
        .read_to_end(&mut xml_bytes)
        .map_err(|e| format!("Gagal membaca word/document.xml: {e}"))?;

    let xml = String::from_utf8_lossy(&xml_bytes);
    let blocks = parse_document_blocks(&xml)?;
    let mut extracted = OldRpsExtracted::default();

    for block in blocks {
        let DocBlock::Table(rows) = block else {
            continue;
        };
        if rows.is_empty() {
            continue;
        }
        let header_joined = rows[0].join(" ").to_lowercase();
        let all_text = rows
            .iter()
            .flat_map(|r| r.iter())
            .cloned()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();

        if all_text.contains("nama mata kuliah") && all_text.contains("capaian pembelajaran") {
            for (idx, row) in rows.iter().enumerate() {
                let r_lower = row.first().map(|s| s.to_lowercase()).unwrap_or_default();
                if idx > 0
                    && rows[idx - 1]
                        .first()
                        .map(|s| s.to_lowercase().contains("nama mata kuliah"))
                        .unwrap_or(false)
                    && let Some(mk) = row.first().map(|s| s.trim()).filter(|s| !s.is_empty())
                {
                    extracted.mk_nama = Some(mk.to_string());
                }
                if r_lower.starts_with("deskripsi")
                    && let Some(val) = row.get(1).map(|s| s.trim()).filter(|s| !s.is_empty())
                {
                    extracted.deskripsi_mk = Some(val.to_string());
                } else if r_lower.starts_with("tujuan")
                    && let Some(val) = row.get(1).map(|s| s.trim()).filter(|s| !s.is_empty())
                {
                    extracted.tujuan_mk = Some(val.to_string());
                } else if r_lower.contains("pustaka utama")
                    && let Some(val) = row.get(1).map(|s| s.trim()).filter(|s| !s.is_empty())
                {
                    extracted.pustaka_utama = Some(val.to_string());
                } else if r_lower.contains("pustaka pendukung")
                    && let Some(val) = row.get(1).map(|s| s.trim()).filter(|s| !s.is_empty())
                {
                    extracted.pustaka_pendukung = Some(val.to_string());
                } else if idx > 0 {
                    let prev_joined = rows[idx - 1].join(" ").to_lowercase();
                    if prev_joined.contains("penyusun rps") && prev_joined.contains("koordinator") {
                        extracted.penyusun_rps = row.get(1).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
                        extracted.koordinator_mk = row.get(2).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
                        extracted.dosen_pengampu = row.get(3).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
                        extracted.koordinator_prodi =
                            row.get(4).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
                    }
                }
            }
            continue;
        }

        if header_joined.contains("minggu") && header_joined.contains("bahan kajian") {
            let headers_lower: Vec<String> = rows[0].iter().map(|h| h.to_lowercase()).collect();
            let col_minggu = headers_lower.iter().position(|h| h.contains("minggu")).unwrap_or(0);
            let col_kemampuan = headers_lower
                .iter()
                .position(|h| h.contains("kemampuan") || h.contains("sub-cpmk"))
                .unwrap_or(1);
            let col_bk = headers_lower
                .iter()
                .position(|h| h.contains("bahan kajian"))
                .unwrap_or(2);
            let col_metode = headers_lower
                .iter()
                .position(|h| h.contains("metode") || h.contains("bentuk"))
                .unwrap_or(3);
            let col_waktu = headers_lower
                .iter()
                .position(|h| h.contains("waktu") || h.contains("alokasi"))
                .unwrap_or(4);
            let col_ref = headers_lower
                .iter()
                .position(|h| h.contains("referensi") || h.contains("pustaka"))
                .unwrap_or_else(|| headers_lower.len().saturating_sub(1));

            for row in rows.iter().skip(1) {
                let minggu = row.get(col_minggu).map(|s| s.trim()).unwrap_or("");
                if minggu.is_empty() {
                    continue;
                }
                let joined_lower = row.join(" ").to_lowercase();
                let is_exam = (row.len() <= 4
                    && (joined_lower.contains("uts")
                        || joined_lower.contains("uas")
                        || joined_lower.contains("ujian")))
                    || minggu.to_lowercase().contains("uts")
                    || minggu.to_lowercase().contains("uas");

                let kemampuan = row.get(col_kemampuan).map(|s| s.trim()).unwrap_or("").to_string();
                let raw_bk = row.get(col_bk).map(|s| s.trim()).unwrap_or("");
                let clean_bk = crate::services::web_search::sanitize_search_title(raw_bk);
                let metode = row.get(col_metode).map(|s| s.trim()).unwrap_or("").to_string();
                let waktu = row.get(col_waktu).map(|s| s.trim()).unwrap_or("").to_string();
                let referensi = row.get(col_ref).map(|s| s.trim()).unwrap_or("").to_string();

                if !is_exam && !clean_bk.is_empty() {
                    for part in clean_bk.split(['•', ';', '\n']) {
                        let topic = crate::services::web_search::sanitize_search_title(part);
                        if topic.len() > 2
                            && !extracted
                                .unique_bahan_kajians
                                .iter()
                                .any(|x| x.eq_ignore_ascii_case(&topic))
                        {
                            extracted.unique_bahan_kajians.push(topic);
                        }
                    }
                }

                extracted.weeks.push(OldRpsWeek {
                    minggu_ke: minggu.to_string(),
                    is_ujian: is_exam,
                    kemampuan_akhir: kemampuan,
                    bahan_kajian: clean_bk,
                    metode_pembelajaran: metode,
                    alokasi_waktu: waktu,
                    referensi,
                });
            }
        }
    }

    Ok(extracted)
}
