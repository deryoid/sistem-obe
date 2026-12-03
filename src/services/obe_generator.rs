use laravel::http::client;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{BahanKajian, Cpl, Cpmk, MataKuliah, SubCpmk};
use crate::services::docx_analyzer::OldRpsExtracted;
use crate::services::web_search::{self, SearchResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedWeekPlan {
    pub minggu_ke: String,
    pub is_ujian: bool,
    pub kemampuan_akhir: String,
    pub bahan_kajian: String,
    pub bentuk_pembelajaran: String,
    pub metode_pembelajaran: String,
    pub modalitas: String,
    pub alokasi_waktu: String,
    pub pengalaman_belajar: String,
    pub kriteria_penilaian: String,
    pub indikator_penilaian: String,
    pub bobot_persen: f64,
    #[serde(default)]
    pub bobot_label: String,
    pub referensi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedRpsDraft {
    pub deskripsi_mk: String,
    pub tujuan_mk: String,
    pub pustaka_utama: String,
    pub pustaka_pendukung: String,
    pub media_pembelajaran: String,
    pub minggu_plans: Vec<GeneratedWeekPlan>,
    pub search_references: Vec<SearchResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedModulDraft {
    pub judul: String,
    pub jenis: String,
    pub tujuan_pembelajaran: String,
    pub alat_bahan: String,
    pub dasar_teori: String,
    pub langkah_kerja: String,
    pub lembar_kerja: String,
    pub rubrik_evaluasi: String,
    pub referensi_google: Vec<SearchResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedBahanDraft {
    pub judul: String,
    pub tipe: String,
    pub ringkasan: String,
    pub konten_markdown: String,
    pub sumber_url: String,
    pub sumber_judul: String,
    pub referensi_google: Vec<SearchResult>,
}

/// Generates an innovative RPS draft (description, objectives, references, and 16-week plan)
/// grounded in the course's mapped `BahanKajian`, `SubCpmk`, and web search references.
pub async fn generate_rps_draft(
    mk: &MataKuliah,
    cpls: &[Cpl],
    cpmks: &[Cpmk],
    sub_cpmks: &[SubCpmk],
    bahan_kajians: &[BahanKajian],
    evaluation_mode: &str,
) -> laravel::Result<GeneratedRpsDraft> {
    generate_rps_draft_with_penguatan(mk, cpls, cpmks, sub_cpmks, bahan_kajians, evaluation_mode, None, None).await
}

/// Generates an RPS draft strengthened with optional uploaded old RPS `Bahan Kajian` and lecturer focus notes.
#[allow(clippy::too_many_arguments)]
pub async fn generate_rps_draft_with_penguatan(
    mk: &MataKuliah,
    cpls: &[Cpl],
    cpmks: &[Cpmk],
    sub_cpmks: &[SubCpmk],
    bahan_kajians: &[BahanKajian],
    evaluation_mode: &str,
    old_rps: Option<&OldRpsExtracted>,
    penguatan_catatan: Option<&str>,
) -> laravel::Result<GeneratedRpsDraft> {
    let focus_kw = penguatan_catatan
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("studi kasus implementasi teknologi jaringan komputer");
    let search_results = web_search::search_web(&format!("{} {focus_kw}", mk.nama), "materi")
        .await
        .unwrap_or_default();

    if let Some(llm_draft) = try_llm_rps(
        mk,
        cpls,
        cpmks,
        sub_cpmks,
        bahan_kajians,
        evaluation_mode,
        &search_results,
        old_rps,
        penguatan_catatan,
    )
    .await
    {
        return Ok(llm_draft);
    }

    Ok(deterministic_rps_draft(
        mk,
        cpls,
        cpmks,
        sub_cpmks,
        bahan_kajians,
        evaluation_mode,
        search_results,
        old_rps,
        penguatan_catatan,
    ))
}

/// Generates a Modul Ajar / Jobsheet Praktikum enriched with Google/Web search references.
pub async fn generate_modul_draft(
    mk: &MataKuliah,
    topik: &str,
    sub_cpmk: Option<&SubCpmk>,
    pertemuan_ke: i32,
    jenis: &str,
) -> laravel::Result<GeneratedModulDraft> {
    let query = format!("{} {} praktikum konfigurasi", mk.nama, topik);
    let refs = web_search::search_web(&query, "praktek").await.unwrap_or_default();

    if let Some(llm_modul) = try_llm_modul(mk, topik, sub_cpmk, pertemuan_ke, jenis, &refs).await {
        return Ok(llm_modul);
    }

    let capaian = sub_cpmk
        .map(|s| format!("{}: {}", s.kode, s.uraian))
        .unwrap_or_else(|| format!("Mahasiswa mampu mempraktikkan {topik} pada mata kuliah {}", mk.nama));

    let ref_lines = format_refs_text(&refs);

    Ok(GeneratedModulDraft {
        judul: format!("Jobsheet Pertemuan {pertemuan_ke}: {topik}"),
        jenis: jenis.to_string(),
        tujuan_pembelajaran: format!(
            "Setelah mengikuti pertemuan ini, mahasiswa diharapkan mampu mencapai {capaian}."
        ),
        alat_bahan: format!(
            "- PC / Laptop dengan RAM minimal 8 GB\n- Perangkat lunak pendukung mata kuliah {}\n- Modul/Jobsheet & Koneksi Internet\n- Dataset / Environment lab untuk topik {}",
            mk.nama, topik
        ),
        dasar_teori: format!(
            "Topik {topik} merupakan bagian inti dari mata kuliah {} (Semester {}, {} SKS). Konsep ini menekankan pemahaman prinsip arsitektur, analisis kebutuhan teknis, serta penerapan standar industri.\n\nReferensi Penelusuran Web:\n{ref_lines}",
            mk.nama, mk.semester, mk.sks
        ),
        langkah_kerja: format!(
            "1. Persiapkan lingkungan kerja dan verifikasi alat/perangkat lunak pendukung untuk {topik}.\n2. Pelajari skenario kasus/topologi atau spesifikasi teknis yang diberikan dosen.\n3. Lakukan konfigurasi/implementasi bertahap sesuai standar operasional prosedur.\n4. Lakukan pengujian fungsionalitas, verifikasi hasil, dan pencatatan log/screenshot bukti kerja.\n5. Analisis kendala (troubleshooting) jika output belum sesuai target capaian."
        ),
        lembar_kerja: format!(
            "Tugas Praktikum ({topik}):\n- Dokumentasikan setiap tahapan implementasi beserta hasil uji coba.\n- Jawab pertanyaan analisis terkait performa, keamanan, dan keandalan solusi.\n- Unggah laporan praktikum sesuai format."
        ),
        rubrik_evaluasi: "Unjuk Kerja Praktikum (50%): Ketepatan konfigurasi, kemandirian, dan troubleshooting.\nLaporan Praktikum (30%): Kelengkapan struktur, analisis hasil, dan sitasi pustaka.\nSikap & Kerjasama (20%): Disiplin, keselamatan kerja, dan kolaborasi tim.".to_string(),
        referensi_google: refs,
    })
}

/// Generates Bahan Ajar / Handout enriched with Google/Web search results.
pub async fn generate_bahan_draft(
    mk: &MataKuliah,
    topik: &str,
    sub_cpmk: Option<&SubCpmk>,
    tipe: &str,
) -> laravel::Result<GeneratedBahanDraft> {
    let query = format!("{} {}", mk.nama, topik);
    let refs = web_search::search_web(&query, "materi").await.unwrap_or_default();

    if let Some(llm_bahan) = try_llm_bahan(mk, topik, sub_cpmk, tipe, &refs).await {
        return Ok(llm_bahan);
    }

    let top_url = refs.first().map(|r| r.url.clone()).unwrap_or_default();
    let top_title = refs.first().map(|r| r.title.clone()).unwrap_or_default();
    let ref_bullets = refs
        .iter()
        .enumerate()
        .map(|(i, r)| format!("{}. [{}]({}) — {}", i + 1, r.title, r.url, r.snippet))
        .collect::<Vec<_>>()
        .join("\n");

    let sub_line = sub_cpmk
        .map(|s| format!("**Target Capaian ({}):** {}\n\n", s.kode, s.uraian))
        .unwrap_or_default();

    Ok(GeneratedBahanDraft {
        judul: format!("Bahan Ajar: {topik} ({})", mk.nama),
        tipe: tipe.to_string(),
        ringkasan: format!(
            "Materi perkuliahan {topik} untuk mata kuliah {} disusun berdasarkan capaian OBE dan referensi penelusuran web terkini.",
            mk.nama
        ),
        konten_markdown: format!(
            "# {topik}\n\n{sub_line}## 1. Konsep Inti\nMateri ini membahas fondasi teknis dan penerapan **{topik}** dalam konteks kurikulum D4 Teknologi Rekayasa Komputer Jaringan.\n\n## 2. Pokok Bahasan\n- Definisi, arsitektur, dan komponen utama {topik}\n- Standar konfigurasi dan praktik terbaik di industri\n- Studi kasus implementasi & evaluasi\n\n## 3. Referensi Hasil Pencarian Web/Google\n{ref_bullets}"
        ),
        sumber_url: top_url,
        sumber_judul: top_title,
        referensi_google: refs,
    })
}

#[allow(clippy::too_many_arguments)]
fn deterministic_rps_draft(
    mk: &MataKuliah,
    cpls: &[Cpl],
    cpmks: &[Cpmk],
    sub_cpmks: &[SubCpmk],
    bahan_kajians: &[BahanKajian],
    evaluation_mode: &str,
    search_results: Vec<SearchResult>,
    old_rps: Option<&OldRpsExtracted>,
    penguatan_catatan: Option<&str>,
) -> GeneratedRpsDraft {
    let cpl_names = cpls.iter().map(|c| c.kode.as_str()).collect::<Vec<_>>().join(", ");
    let cpmk_summary = cpmks
        .iter()
        .map(|c| c.deskripsi.as_str())
        .collect::<Vec<_>>()
        .join("; ");
    let mut bk_subtopics = extract_bk_subtopics(bahan_kajians);
    if let Some(old) = old_rps {
        for topic in &old.unique_bahan_kajians {
            if !bk_subtopics.iter().any(|x| x.eq_ignore_ascii_case(topic)) {
                bk_subtopics.push(topic.clone());
            }
        }
    }
    let old_teaching_weeks: Vec<&str> = old_rps
        .map(|old| {
            old.weeks
                .iter()
                .filter(|w| !w.is_ujian && !w.bahan_kajian.trim().is_empty())
                .map(|w| w.bahan_kajian.as_str())
                .collect()
        })
        .unwrap_or_default();
    let focus_note = penguatan_catatan.map(str::trim).filter(|s| !s.is_empty());

    let alokasi = if mk.sks_praktik > 0 {
        format!(
            "1x{}x50 menit (Teori)\n1x{}x60 menit (Tugas Terstruktur)\n1x{}x60 menit (Praktikum/Mandiri)",
            mk.sks.max(1),
            mk.sks.max(1),
            mk.sks.max(1)
        )
    } else {
        format!("2x{}x50 menit", (mk.sks / 2).max(1))
    };

    let mut plans = Vec::new();
    let slot_labels: Vec<(String, bool)> = if evaluation_mode == "pjbl_komponen" {
        let mut s: Vec<(String, bool)> = (1..=7).map(|w| (w.to_string(), false)).collect();
        s.push(("8".into(), true));
        for w in 9..=13 {
            s.push((w.to_string(), false));
        }
        s.push(("14-15".into(), false));
        s.push(("16".into(), true));
        s
    } else if mk.sks_praktik == 0 {
        let mut s: Vec<(String, bool)> = (1..=7).map(|w| (w.to_string(), false)).collect();
        s.push(("8".into(), true));
        for w in 9..=15 {
            s.push((w.to_string(), false));
        }
        s.push(("16".into(), true));
        s
    } else {
        let mut s: Vec<(String, bool)> = (1..=7).map(|w| (w.to_string(), false)).collect();
        s.push(("8-9".into(), true));
        for w in 10..=16 {
            s.push((w.to_string(), false));
        }
        s.push(("17-18".into(), true));
        s
    };

    let teaching_count = slot_labels.iter().filter(|(_, u)| !*u).count().max(1) as f64;
    let per_week_weight = if evaluation_mode == "pjbl_komponen" {
        (70.0 / teaching_count * 10.0).round() / 10.0
    } else if mk.sks_praktik == 0 {
        (40.0 / teaching_count * 10.0).round() / 10.0
    } else {
        (50.0 / teaching_count * 10.0).round() / 10.0
    };

    let half_block_label = if evaluation_mode == "pjbl_komponen" {
        String::new()
    } else if mk.sks_praktik == 0 {
        "• Sikap 10 %\n• Tugas 10 %".to_string()
    } else {
        "• Sikap 2.5 %\n• Tugas 7.5 %\n• Kerja 12.5 %\n• Laporan 2.5 %".to_string()
    };

    let mut sub_idx = 0usize;
    for (idx, (minggu_label, is_ujian)) in slot_labels.iter().enumerate() {
        let w = idx + 1;
        if *is_ujian {
            let is_uts = idx < 10;
            let exam_bobot = if evaluation_mode == "pjbl_komponen" {
                15.0
            } else if mk.sks_praktik == 0 {
                30.0
            } else {
                25.0
            };
            let title = if evaluation_mode == "pjbl_komponen" {
                if is_uts {
                    "UJIAN TENGAH SEMESTER"
                } else {
                    "UJIAN AKHIR SEMESTER"
                }
            } else if mk.sks_praktik == 0 {
                if is_uts {
                    "UTS (mencakup materi pertemuan 1 – 7)"
                } else {
                    "UAS (mencakup materi pertemuan 9 – 15)"
                }
            } else if is_uts {
                "UTS dan Ujian Praktikum"
            } else {
                "UAS dan UAS Praktikum"
            };
            plans.push(GeneratedWeekPlan {
                minggu_ke: minggu_label.clone(),
                is_ujian: true,
                kemampuan_akhir: title.into(),
                bahan_kajian: if is_uts {
                    "Evaluasi materi paruh pertama semester".into()
                } else {
                    "Evaluasi akhir semester & integrasi capaian MK".into()
                },
                bentuk_pembelajaran: "Evaluasi".into(),
                metode_pembelajaran: if evaluation_mode == "pjbl_komponen" && !is_uts {
                    "Project Based Learning & Tes Tertulis".into()
                } else {
                    "Tes Tertulis & Unjuk Kerja".into()
                },
                modalitas: "Luring".into(),
                alokasi_waktu: alokasi.clone(),
                pengalaman_belajar: "Mahasiswa menyelesaikan evaluasi tengah/akhir semester sesuai kisi-kisi.".into(),
                kriteria_penilaian: "Ketepatan analisis dan keterampilan praktik sesuai rubrik.".into(),
                indikator_penilaian: "Skor sumatif minimal 50 / tuntas seluruh CPMK.".into(),
                bobot_persen: exam_bobot,
                bobot_label: format!("{exam_bobot:.0} %"),
                referensi: "[1], [2]".into(),
            });
            continue;
        }

        let old_week_topic = old_teaching_weeks.get(sub_idx).copied().map(str::trim);
        let bk_topic = bk_subtopics
            .get(sub_idx % bk_subtopics.len().max(1))
            .cloned()
            .unwrap_or_else(|| format!("Konsep & Implementasi {}", mk.nama));
        let web_topic = search_results
            .get(sub_idx % search_results.len().max(1))
            .map(|r| crate::services::web_search::sanitize_search_title(&r.title));

        let (sub_text, core_topic, parts) = if let Some(sub) = sub_cpmks.get(sub_idx) {
            sub_idx += 1;
            let short = clean_sub_phrase(&sub.uraian);
            let clauses = split_topic_clauses(&short);
            (format!("{}: {}", sub.kode, sub.uraian), short, clauses)
        } else {
            sub_idx += 1;
            let short = format!("{bk_topic} pada {}", mk.nama);
            let clauses = vec![bk_topic.clone(), format!("Implementasi studi kasus {bk_topic}")];
            (
                format!(
                    "Mahasiswa mampu menganalisis dan mengimplementasikan {bk_topic} pada {}",
                    mk.nama
                ),
                short,
                clauses,
            )
        };

        let mut bullets = Vec::new();
        if w == 1 {
            bullets.push("• Ruang lingkup pokok bahasan dan kontrak perkuliahan".to_string());
            bullets.push("• Indikator penilaian akhir dan capaian OBE".to_string());
        }
        if let Some(old_bk) = old_week_topic.filter(|s| !s.is_empty()) {
            for seg in old_bk.split(['•', ';', '\n']).map(str::trim).filter(|s| s.len() > 2) {
                let clean = web_search::sanitize_search_title(seg);
                if !clean.is_empty() && !bullets.iter().any(|b| b.eq_ignore_ascii_case(&format!("• {clean}"))) {
                    bullets.push(format!("• {clean}"));
                }
            }
        }
        for c in &parts {
            if !bullets.iter().any(|b| b.to_lowercase().contains(&c.to_lowercase())) {
                bullets.push(format!("• {c}"));
            }
        }
        if !bk_topic.is_empty()
            && !bullets
                .iter()
                .any(|b| b.to_lowercase().contains(&bk_topic.to_lowercase()))
        {
            bullets.push(format!("• Pendalaman bahan kajian: {bk_topic}"));
        }
        if let Some(note) = focus_note
            && (w == 1 || w % 4 == 0 || w >= 13)
        {
            bullets.push(format!("• Penguatan kompetensi MK: {note}"));
        }
        if let Some(wt) = web_topic.filter(|s| !s.is_empty()) {
            bullets.push(format!("• Studi kasus & referensi industri: {wt}"));
        } else {
            bullets.push(format!(
                "• Studi kasus & penerapan {core_topic} di bidang teknologi komputer jaringan"
            ));
        }

        let metode = if w >= 13 {
            "Project Based Learning, Presentasi Kasus"
        } else if w % 2 == 0 {
            "Diskusi Kelompok, Case Study, Problem Based Learning"
        } else {
            "Pembelajaran Kolaboratif, Case Study, Diskusi Teknis"
        };

        let bentuk = if mk.sks_praktik > 0 {
            "Kuliah, Praktikum"
        } else {
            "Kuliah"
        };

        let p1 = parts.first().cloned().unwrap_or_else(|| core_topic.clone());
        let p2 = parts
            .get(1)
            .cloned()
            .unwrap_or_else(|| format!("penerapan {core_topic}"));

        let pengalaman = format!(
            "• Mahasiswa mengeksplorasi dan menganalisis konsep {p1}\n• Mahasiswa membandingkan pendekatan serta mempraktikkan {p2}\n• Mahasiswa memecahkan studi kasus nyata terkait {bk_topic} secara kolaboratif"
        );
        let kriteria = format!(
            "Ketepatan mahasiswa dalam:\n• menjelaskan ruang lingkup dan prinsip {p1}\n• menerapkan prosedur/metode {p2}\n• menganalisis studi kasus serta menyimpulkan solusi teknis"
        );
        let indikator = format!(
            "Mahasiswa mampu:\n• memahami konsep {p1}\n• mendemonstrasikan penyelesaian terkait {p2}\n• menerapkan {core_topic} pada permasalahan dunia kerja/industri"
        );

        let row_bobot_label = if evaluation_mode == "pjbl_komponen" {
            format!("{per_week_weight:.0}%")
        } else {
            half_block_label.clone()
        };

        plans.push(GeneratedWeekPlan {
            minggu_ke: minggu_label.clone(),
            is_ujian: false,
            kemampuan_akhir: sub_text,
            bahan_kajian: bullets.join("\n"),
            bentuk_pembelajaran: bentuk.into(),
            metode_pembelajaran: metode.into(),
            modalitas: "-Auditori dan Visual secara daring\n-Kinestetik secara luring".into(),
            alokasi_waktu: alokasi.clone(),
            pengalaman_belajar: pengalaman,
            kriteria_penilaian: kriteria,
            indikator_penilaian: indikator,
            bobot_persen: per_week_weight,
            bobot_label: row_bobot_label,
            referensi: "[1], [2]".into(),
        });
    }

    let pustaka_utama = {
        let mut lines = Vec::new();
        if let Some(old_p) = old_rps
            .and_then(|o| o.pustaka_utama.as_deref())
            .filter(|s| !s.is_empty())
        {
            lines.push(old_p.to_string());
        }
        if !search_results.is_empty() {
            for (i, r) in search_results.iter().take(4).enumerate() {
                lines.push(format!("[{}] {} ({})", i + 1, r.title, r.url));
            }
        } else if lines.is_empty() {
            lines.push(format!(
                "[1] Referensi Utama Kurikulum D4 TRKJ untuk {}\n[2] Standar Industri & Modul Ajar Politala ({})",
                mk.nama, mk.kode
            ));
        }
        lines.join("\n")
    };

    let bk_names = bahan_kajians
        .iter()
        .take(5)
        .map(|b| b.nama.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let bk_clause = if bk_names.is_empty() {
        cpmk_summary.clone()
    } else {
        bk_names
    };
    let penguatan_suffix = focus_note
        .map(|n| format!(" Penguatan khusus diarahkan pada: {n}."))
        .unwrap_or_default();

    GeneratedRpsDraft {
        deskripsi_mk: format!(
            "Mata kuliah {} ({}, {} SKS) membekali mahasiswa D4 Teknologi Rekayasa Komputer Jaringan untuk menguasai {} dengan pendekatan studi kasus industri dan problem-based learning untuk memenuhi {}.{}",
            mk.nama, mk.kode, mk.sks, bk_clause, cpl_names, penguatan_suffix
        ),
        tujuan_mk: format!(
            "Membekali mahasiswa kemampuan menganalisis, merancang, dan mengimplementasikan konsep {} secara profesional serta memecahkan permasalahan nyata di bidang teknologi komputer jaringan.{}",
            mk.nama, penguatan_suffix
        ),
        pustaka_utama,
        pustaka_pendukung: old_rps
            .and_then(|o| o.pustaka_pendukung.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                "Dokumentasi Resmi Vendor, Standar SKKNI/ACM/IEEE, dan Studi Kasus Industri TRKJ Politala.".into()
            }),
        media_pembelajaran: "Perangkat Lunak Simulasi/Lab, LMS Politala, Proyektor, Laptop/PC Laboratorium.".into(),
        minggu_plans: plans,
        search_references: search_results,
    }
}

fn extract_bk_subtopics(bahan_kajians: &[BahanKajian]) -> Vec<String> {
    let mut items = Vec::new();
    for bk in bahan_kajians {
        if let Some(ref desc) = bk.deskripsi {
            let normalized = desc.replace('\n', " ");
            let mut cur = String::new();
            for token in normalized.split_whitespace() {
                let is_alpha_marker =
                    token.len() == 2 && token.as_bytes()[0].is_ascii_alphabetic() && token.ends_with('.');
                if is_alpha_marker {
                    if !cur.trim().is_empty() {
                        items.push(cur.trim().to_string());
                    }
                    cur.clear();
                } else {
                    if !cur.is_empty() {
                        cur.push(' ');
                    }
                    cur.push_str(token);
                }
            }
            if !cur.trim().is_empty() {
                items.push(cur.trim().to_string());
            }
        } else if !bk.nama.trim().is_empty() {
            items.push(bk.nama.trim().to_string());
        }
    }
    items
}

fn clean_sub_phrase(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    for prefix in [
        "Mahasiswa mampu menjelaskan dan mempraktikkan ",
        "Mahasiswa Mampu Menjelaskan dan Mempraktikkan ",
        "Mahasiswa mampu memahami dan menjelaskan ",
        "Mahasiswa Mampu memahami dan menjelaskan ",
        "Mahasiswa mampu memahami ",
        "Mahasiswa Mampu memahami ",
        "Mahasiswa mampu menjelaskan ",
        "Mahasiswa Mampu Menjelaskan ",
        "Mahasiswa mampu mempraktikkan ",
        "Mahasiswa Mampu Mempraktikkan ",
        "Mahasiswa mampu menganalisis ",
        "Mahasiswa mampu menerapkan ",
        "Mahasiswa mampu menggunakan ",
        "Mahasiswa mampu membuat ",
        "Mahasiswa mampu merancang ",
        "Mahasiswa mampu ",
        "Mahasiswa Mampu ",
    ] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest.trim().to_string();
            break;
        }
    }
    s
}

fn split_topic_clauses(phrase: &str) -> Vec<String> {
    let mut parts: Vec<String> = phrase
        .split([',', ';'])
        .flat_map(|seg| seg.split(" serta "))
        .flat_map(|seg| seg.split(" dan "))
        .map(str::trim)
        .filter(|s| s.len() > 3)
        .map(|s| {
            let mut chars = s.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect();
    if parts.is_empty() {
        parts.push(phrase.to_string());
    }
    parts.into_iter().take(4).collect()
}

/// Builds MK-specific Penilaian Sikap, Kisi-kisi Tugas/UTS/UAS (total skor 100 each), and optional
/// Praktikum rubrics when the course has practical SKS (`sks_praktik > 0`).
pub fn build_mk_rubrics(
    mk: &MataKuliah,
    sub_cpmks: &[SubCpmk],
    bahan_kajians: &[BahanKajian],
) -> Vec<(String, String, String, serde_json::Value)> {
    let mut out = Vec::new();
    let bk_subtopics = extract_bk_subtopics(bahan_kajians);

    out.push((
        "sikap".into(),
        "Penilaian Sikap (Kehadiran 50% & Keaktifan 50%)".into(),
        "Observasi dan Partisipasi".into(),
        serde_json::json!([
            {"Deskripsi Keaktifan": "Tenang, memperhatikan, solutif, aktif berdiskusi dan bekerjasama", "Skor": "90 – 100"},
            {"Deskripsi Keaktifan": "Tenang, memperhatikan, bertanya", "Skor": "80 – 89"},
            {"Deskripsi Keaktifan": "Tenang, memperhatikan", "Skor": "70 – 79"},
            {"Deskripsi Keaktifan": "Tenang namun tidak memperhatikan", "Skor": "60 – 69"},
            {"Deskripsi Keaktifan": "Tidak tenang dan tidak memperhatikan", "Skor": "0 – 59"}
        ]),
    ));

    let make_kisi = |slice: &[SubCpmk], mode: &str| -> serde_json::Value {
        let count = slice.len().clamp(4, 6);
        let scores: Vec<i32> = match count {
            4 => vec![25, 25, 25, 25],
            5 => vec![20, 20, 20, 20, 20],
            _ => vec![15, 15, 20, 15, 15, 20],
        };
        let mut rows = Vec::new();
        for (idx, &skor) in scores.iter().enumerate().take(count) {
            let sub = slice.get(idx);
            let sub_label = sub
                .map(|s| format!("{}: {}", s.kode, clean_sub_phrase(&s.uraian)))
                .unwrap_or_else(|| {
                    bk_subtopics
                        .get(idx % bk_subtopics.len().max(1))
                        .cloned()
                        .unwrap_or_else(|| format!("Topik {} Pertemuan {}", mk.nama, idx + 1))
                });
            let pokok = sub
                .map(|s| clean_sub_phrase(&s.uraian))
                .or_else(|| bk_subtopics.get(idx).cloned())
                .unwrap_or_else(|| mk.nama.clone());
            let soal = match mode {
                "tugas" => format!("Studi kasus & analisis terstruktur: {pokok}"),
                "uts" => format!("Soal analisis & pemecahan masalah paruh pertama: {pokok}"),
                _ => format!("Soal evaluasi integratif & penerapan kasus: {pokok}"),
            };
            let half = skor / 2;
            let panduan = format!(
                "Ketepatan konsep bernilai {half} poin. Analisis dan penerapan studi kasus bernilai {} poin.",
                skor - half
            );
            rows.push(serde_json::json!({
                "No Soal": (idx + 1).to_string(),
                "Kisi-kisi Soal": soal,
                "Pokok Bahasan": pokok,
                "Sub-CPMK": sub_label,
                "Panduan Skoring": panduan,
                "Skor": skor
            }));
        }
        serde_json::Value::Array(rows)
    };

    let mid = (sub_cpmks.len() / 2).max(1).min(sub_cpmks.len());
    let first_half = if sub_cpmks.is_empty() {
        &[][..]
    } else {
        &sub_cpmks[..mid]
    };
    let second_half = if sub_cpmks.len() <= mid {
        first_half
    } else {
        &sub_cpmks[mid..]
    };

    out.push((
        "tugas".into(),
        "Penilaian Tugas".into(),
        "Penugasan terstruktur (analisis dan studi kasus)".into(),
        make_kisi(sub_cpmks, "tugas"),
    ));
    out.push((
        "uts".into(),
        "Penilaian UTS".into(),
        "Tes tertulis".into(),
        make_kisi(first_half, "uts"),
    ));
    out.push((
        "uas".into(),
        "Penilaian UAS".into(),
        "Tes tertulis".into(),
        make_kisi(second_half, "uas"),
    ));

    if mk.sks_praktik > 0 {
        out.push((
            "kerja_praktikum".into(),
            "Penilaian Kerja Praktikum".into(),
            "Observasi Unjuk Kerja".into(),
            serde_json::json!([
                {"Deskripsi Kerja/Praktikum": "Bekerja sesuai panduan, bekerjasama baik, solutif, mampu mengoperasikan peralatan", "Skor": "85-100"},
                {"Deskripsi Kerja/Praktikum": "Bekerja sesuai panduan dan bekerjasama dengan baik", "Skor": "80-84"},
                {"Deskripsi Kerja/Praktikum": "Bekerja kurang sesuai panduan dan kurang bekerjasama", "Skor": "70-79"},
                {"Deskripsi Kerja/Praktikum": "Tidak bekerja sesuai panduan dan tidak bekerjasama", "Skor": "0-69"}
            ]),
        ));
        out.push((
            "laporan_praktikum".into(),
            "Penilaian Laporan Praktikum".into(),
            "Pemeriksaan Hasil Laporan".into(),
            serde_json::json!([
                {"Deskripsi Laporan Praktikum": "Struktur laporan lengkap, rapi, pembahasan detail dan benar, pustaka terbaru dan relevan", "Skor": "85-100"},
                {"Deskripsi Laporan Praktikum": "Struktur laporan lengkap, rapi, pembahasan sesuai hasil praktikum", "Skor": "80-84"},
                {"Deskripsi Laporan Praktikum": "Struktur laporan lengkap", "Skor": "70-79"},
                {"Deskripsi Laporan Praktikum": "Laporan tidak lengkap dan terlambat mengumpulkan", "Skor": "0-69"}
            ]),
        ));
        out.push((
            "ujian_praktikum".into(),
            "Penilaian Ujian Praktikum".into(),
            "Observasi Unjuk Kerja".into(),
            serde_json::json!([
                {"Deskripsi Keterampilan": "Hasil praktik memenuhi spesifikasi target secara penuh, rapi, dan terdokumentasi baik", "Skor": "85-100"},
                {"Deskripsi Keterampilan": "Hasil praktik sesuai spesifikasi dengan minor penyesuaian", "Skor": "80-84"},
                {"Deskripsi Keterampilan": "Hasil praktik sebagian sesuai spesifikasi", "Skor": "70-79"},
                {"Deskripsi Keterampilan": "Hasil praktik tidak sesuai spesifikasi target", "Skor": "0-69"}
            ]),
        ));
    }

    out
}

#[allow(clippy::too_many_arguments)]
async fn try_llm_rps(
    mk: &MataKuliah,
    cpls: &[Cpl],
    cpmks: &[Cpmk],
    sub_cpmks: &[SubCpmk],
    bahan_kajians: &[BahanKajian],
    evaluation_mode: &str,
    search_results: &[SearchResult],
    old_rps: Option<&OldRpsExtracted>,
    penguatan_catatan: Option<&str>,
) -> Option<GeneratedRpsDraft> {
    let bk_summary: Vec<_> = bahan_kajians
        .iter()
        .map(|b| format!("{}: {} ({})", b.kode, b.nama, b.deskripsi.as_deref().unwrap_or("")))
        .collect();
    let old_bk_note = old_rps
        .map(|o| format!("Bahan Kajian RPS Lama: {:?}", o.unique_bahan_kajians))
        .unwrap_or_default();
    let focus_str = penguatan_catatan
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("Penguatan Khusus Dosen: {s}"))
        .unwrap_or_default();
    let prompt = format!(
        "Buat draf RPS OBE Politala yang inovatif dan terapan dalam JSON valid untuk Mata Kuliah {} ({}, {} SKS [{}T/{}P], Semester {}).\nCPL: {:?}\nCPMK: {:?}\nSub-CPMK: {:?}\nBahan Kajian Kurikulum: {:?}\n{}\n{}\nMode Evaluasi: {}\nReferensi Web: {:?}\nKetentuan isi: setiap pertemuan bahan_kajian harus berbentuk daftar poin ('• ...') mencakup topik inti, pendalaman teknis, dan studi kasus nyata di bidang komputer jaringan/industri (jangan pasif 1 baris, dan jangan tulis '| PDF'). pengalaman_belajar, kriteria_penilaian ('Ketepatan mahasiswa dalam:\\n• ...'), dan indikator_penilaian ('Mahasiswa mampu:\\n• ...') harus terstruktur poin-poin.\nKembalikan JSON dengan keys: deskripsi_mk, tujuan_mk, pustaka_utama, pustaka_pendukung, media_pembelajaran, minggu_plans (array dengan keys: minggu_ke, is_ujian, kemampuan_akhir, bahan_kajian, bentuk_pembelajaran, metode_pembelajaran, modalitas, alokasi_waktu, pengalaman_belajar, kriteria_penilaian, indikator_penilaian, bobot_persen, bobot_label, referensi).",
        mk.nama,
        mk.kode,
        mk.sks,
        mk.sks_teori,
        mk.sks_praktik,
        mk.semester,
        cpls.iter()
            .map(|c| format!("{}: {}", c.kode, c.deskripsi))
            .collect::<Vec<_>>(),
        cpmks
            .iter()
            .map(|c| format!("{}: {}", c.kode, c.deskripsi))
            .collect::<Vec<_>>(),
        sub_cpmks
            .iter()
            .map(|s| format!("{}: {}", s.kode, s.uraian))
            .collect::<Vec<_>>(),
        bk_summary,
        old_bk_note,
        focus_str,
        evaluation_mode,
        search_results
            .iter()
            .map(|r| format!("{} - {}", r.title, r.url))
            .collect::<Vec<_>>(),
    );

    let json_val = call_openai_json(&prompt).await?;
    let mut draft: GeneratedRpsDraft = serde_json::from_value(json_val).ok()?;
    draft.search_references = search_results.to_vec();
    Some(draft)
}

async fn try_llm_modul(
    mk: &MataKuliah,
    topik: &str,
    sub_cpmk: Option<&SubCpmk>,
    pertemuan_ke: i32,
    jenis: &str,
    refs: &[SearchResult],
) -> Option<GeneratedModulDraft> {
    let prompt = format!(
        "Buat Modul Ajar/Jobsheet Praktikum Politala dalam JSON valid untuk MK {} pertemuan {} topik '{}', jenis '{}', Sub-CPMK {:?}, referensi {:?}. Keys: judul, jenis, tujuan_pembelajaran, alat_bahan, dasar_teori, langkah_kerja, lembar_kerja, rubrik_evaluasi.",
        mk.nama,
        pertemuan_ke,
        topik,
        jenis,
        sub_cpmk.map(|s| &s.uraian),
        refs.iter()
            .map(|r| format!("{} ({})", r.title, r.url))
            .collect::<Vec<_>>(),
    );
    let json_val = call_openai_json(&prompt).await?;
    let mut draft: GeneratedModulDraft = serde_json::from_value(json_val).ok()?;
    draft.referensi_google = refs.to_vec();
    Some(draft)
}

async fn try_llm_bahan(
    mk: &MataKuliah,
    topik: &str,
    sub_cpmk: Option<&SubCpmk>,
    tipe: &str,
    refs: &[SearchResult],
) -> Option<GeneratedBahanDraft> {
    let prompt = format!(
        "Buat Bahan Ajar dalam JSON valid untuk MK {} topik '{}', tipe '{}', Sub-CPMK {:?}, referensi {:?}. Keys: judul, tipe, ringkasan, konten_markdown, sumber_url, sumber_judul.",
        mk.nama,
        topik,
        tipe,
        sub_cpmk.map(|s| &s.uraian),
        refs.iter()
            .map(|r| format!("{} ({})", r.title, r.url))
            .collect::<Vec<_>>(),
    );
    let json_val = call_openai_json(&prompt).await?;
    let mut draft: GeneratedBahanDraft = serde_json::from_value(json_val).ok()?;
    draft.referensi_google = refs.to_vec();
    Some(draft)
}

async fn call_openai_json(prompt: &str) -> Option<Value> {
    let settings = web_search::load_settings_map().await.ok()?;
    let api_key = settings.get("openai_api_key").filter(|v| !v.is_empty())?;
    let base_url = settings
        .get("openai_base_url")
        .filter(|v| !v.is_empty())
        .map(String::as_str)
        .unwrap_or("https://api.openai.com/v1");
    let model = settings
        .get("openai_model")
        .filter(|v| !v.is_empty())
        .map(String::as_str)
        .unwrap_or("gpt-4o-mini");

    let endpoint = format!("{}/chat/completions", base_url.trim_end_matches('/'));
    let response = client::post(&endpoint)
        .header("Authorization", format!("Bearer {api_key}"))
        .json(serde_json::json!({
            "model": model,
            "response_format": { "type": "json_object" },
            "messages": [
                { "role": "system", "content": "Anda adalah pakar kurikulum OBE pendidikan tinggi vokasi (Politala). Jawab hanya dalam format JSON valid berbahasa Indonesia." },
                { "role": "user", "content": prompt }
            ]
        }))
        .timeout(30.seconds())
        .await
        .ok()?;

    if !response.successful() {
        return None;
    }

    let body: Value = response.json().ok()?;
    let content = body.pointer("/choices/0/message/content").and_then(|v| v.as_str())?;
    serde_json::from_str(content).ok()
}

fn format_refs_text(refs: &[SearchResult]) -> String {
    if refs.is_empty() {
        return "- Referensi standar kurikulum TRKJ Politala".to_string();
    }
    refs.iter()
        .enumerate()
        .map(|(i, r)| format!("{}. {} — {} ({})", i + 1, r.title, r.snippet, r.url))
        .collect::<Vec<_>>()
        .join("\n")
}
