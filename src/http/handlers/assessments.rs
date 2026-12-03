use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::db::{self, col, values};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::dashboard;
use crate::models::{Cpl, Cpmk, KelasKuliah, Mahasiswa, MataKuliah, NilaiMahasiswa, RpsDocument, RpsPenilaian, User};

#[derive(db::FromRow)]
struct KelasMhsRow {
    mahasiswa_id: i64,
}

#[derive(db::FromRow)]
struct IdRow {
    id: i64,
}

#[derive(Serialize)]
pub struct StudentGradeSummary {
    pub mahasiswa_id: i64,
    pub nim: String,
    pub nama: String,
    pub nilai_akhir: f64,
    pub huruf_mutu: &'static str,
    pub lulus: bool,
    pub scores: HashMap<i64, f64>,
    pub cpmk_scores: HashMap<String, f64>,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    let kelas_list = KelasKuliah::query().order_by(KelasKuliah::id.desc()).get().await?;
    let mks = MataKuliah::all().await?;
    let rps_docs = RpsDocument::all().await?;
    let cpl_summary = dashboard::compute_cpl_summary().await?;

    let mk_map: HashMap<i64, &MataKuliah> = mks.iter().map(|m| (m.id, m)).collect();
    let kelas_views: Vec<_> = kelas_list
        .iter()
        .map(|k| {
            let mk = mk_map.get(&k.mata_kuliah_id).copied();
            serde_json::json!({
                "id": k.id,
                "nama_kelas": k.nama_kelas,
                "tahun_akademik": k.tahun_akademik,
                "semester_label": k.semester_label,
                "mata_kuliah_id": k.mata_kuliah_id,
                "rps_document_id": k.rps_document_id,
                "mk_kode": mk.map(|m| m.kode.as_str()).unwrap_or("-"),
                "mk_nama": mk.map(|m| m.nama.as_str()).unwrap_or("-"),
                "semester": mk.map(|m| m.semester).unwrap_or(1),
            })
        })
        .collect();

    let rps_options: Vec<_> = rps_docs
        .iter()
        .map(|r| {
            let mk = mk_map.get(&r.mata_kuliah_id).copied();
            serde_json::json!({
                "id": r.id,
                "mata_kuliah_id": r.mata_kuliah_id,
                "label": format!("{} — {} ({})", mk.map(|m| m.kode.as_str()).unwrap_or("-"), mk.map(|m| m.nama.as_str()).unwrap_or("-"), r.tahun_ajaran),
            })
        })
        .collect();

    Ok(inertia::render(
        "assessments/Index",
        props! {
            kelas_list => kelas_views,
            rps_options,
            cpl_summary,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreKelasInput {
    #[validate(required)]
    pub rps_document_id: i64,
    #[validate(required, max_length(80))]
    pub nama_kelas: String,
    #[validate(required)]
    pub tahun_akademik: String,
    #[validate(required)]
    pub semester_label: String,
}

pub async fn store_kelas(user: Authenticated<User>, Valid(form): Valid<StoreKelasInput>) -> laravel::Result<Redirect> {
    let rps = RpsDocument::find_or_fail(form.rps_document_id).await?;
    let kelas = create!(KelasKuliah {
        mata_kuliah_id: rps.mata_kuliah_id,
        rps_document_id: Some(rps.id),
        dosen_id: Some(user.id),
        nama_kelas: form.nama_kelas.trim(),
        tahun_akademik: form.tahun_akademik.trim(),
        semester_label: form.semester_label.trim(),
    })
    .await?;

    Ok(redirect!(show, kelas.id).with("status", "Kelas perkuliahan berhasil dibuat."))
}

pub async fn show(_user: Authenticated<User>, kelas: KelasKuliah) -> laravel::Result<Page> {
    let mk = MataKuliah::find_or_fail(kelas.mata_kuliah_id).await?;
    let rps_id = kelas.rps_document_id.unwrap_or(0);
    let penilaians = RpsPenilaian::query()
        .filter(RpsPenilaian::rps_document_id.eq(rps_id))
        .order_by(RpsPenilaian::urutan.asc())
        .get()
        .await?;

    let km_rows: Vec<KelasMhsRow> = db::table("kelas_mahasiswas")
        .select(["mahasiswa_id"])
        .filter(col("kelas_kuliah_id").eq(kelas.id))
        .get()
        .await?;
    let mhs_ids: Vec<i64> = km_rows.into_iter().map(|r| r.mahasiswa_id).collect();
    let mahasiswas = if mhs_ids.is_empty() {
        Vec::new()
    } else {
        Mahasiswa::query()
            .filter(Mahasiswa::id.is_in(mhs_ids))
            .order_by(Mahasiswa::nim.asc())
            .get()
            .await?
    };

    let nilais = NilaiMahasiswa::query()
        .filter(NilaiMahasiswa::kelas_kuliah_id.eq(kelas.id))
        .get()
        .await?;

    let cpmk_rows: Vec<IdRow> = db::table("cpmk_mk_mappings")
        .select(["cpmk_id as id"])
        .filter(col("mata_kuliah_id").eq(mk.id))
        .get()
        .await?;
    let cpmk_ids: Vec<i64> = cpmk_rows.into_iter().map(|r| r.id).collect();
    let cpmks = if cpmk_ids.is_empty() {
        Vec::new()
    } else {
        Cpmk::query()
            .filter(Cpmk::id.is_in(cpmk_ids))
            .order_by(Cpmk::kode.asc())
            .get()
            .await?
    };
    let cpl_rows: Vec<IdRow> = db::table("cpl_mk_mappings")
        .select(["cpl_id as id"])
        .filter(col("mata_kuliah_id").eq(mk.id))
        .get()
        .await?;
    let cpl_ids: Vec<i64> = cpl_rows.into_iter().map(|r| r.id).collect();
    let cpls = if cpl_ids.is_empty() {
        Vec::new()
    } else {
        Cpl::query().filter(Cpl::id.is_in(cpl_ids)).get().await?
    };

    let cpmk_code_map: HashMap<i64, String> = cpmks.iter().map(|c| (c.id, c.kode.clone())).collect();
    let total_bobot: f64 = penilaians.iter().map(|p| p.bobot_persen).sum();

    let mut nilai_lookup: HashMap<(i64, i64), f64> = HashMap::new();
    for n in nilais {
        nilai_lookup.insert((n.mahasiswa_id, n.rps_penilaian_id), n.skor);
    }

    let mut student_summaries = Vec::with_capacity(mahasiswas.len());
    for m in &mahasiswas {
        let mut scores = HashMap::new();
        let mut weighted_sum = 0.0;
        let mut cpmk_acc: HashMap<String, (f64, f64)> = HashMap::new();

        for p in &penilaians {
            let skor = nilai_lookup.get(&(m.id, p.id)).copied().unwrap_or(0.0);
            scores.insert(p.id, skor);
            weighted_sum += skor * (p.bobot_persen / 100.0);

            if let Some(cid) = p.cpmk_id
                && let Some(kode) = cpmk_code_map.get(&cid)
            {
                let e = cpmk_acc.entry(kode.clone()).or_insert((0.0, 0.0));
                e.0 += skor * p.bobot_persen;
                e.1 += p.bobot_persen;
            }
        }

        let nilai_akhir = if total_bobot > 0.0 {
            (weighted_sum * (100.0 / total_bobot) * 100.0).round() / 100.0
        } else {
            0.0
        };

        let mut cpmk_scores = HashMap::new();
        for (kode, (s, w)) in cpmk_acc {
            if w > 0.0 {
                cpmk_scores.insert(kode, (s / w * 100.0).round() / 100.0);
            }
        }
        if cpmk_scores.is_empty() {
            for c in &cpmks {
                cpmk_scores.insert(c.kode.clone(), nilai_akhir);
            }
        }

        student_summaries.push(StudentGradeSummary {
            mahasiswa_id: m.id,
            nim: m.nim.clone(),
            nama: m.nama.clone(),
            nilai_akhir,
            huruf_mutu: grade_letter(nilai_akhir),
            lulus: nilai_akhir >= 55.0,
            scores,
            cpmk_scores,
        });
    }

    let class_avg = if student_summaries.is_empty() {
        0.0
    } else {
        (student_summaries.iter().map(|s| s.nilai_akhir).sum::<f64>() / student_summaries.len() as f64 * 100.0).round()
            / 100.0
    };

    Ok(inertia::render(
        "assessments/Show",
        props! {
            kelas,
            mk,
            penilaians,
            cpmks,
            cpls,
            student_summaries,
            class_avg,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreStudentInput {
    #[validate(required, max_length(40))]
    pub nim: String,
    #[validate(required, max_length(200))]
    pub nama: String,
    pub angkatan: Option<i32>,
}

pub async fn store_student(
    _user: Authenticated<User>,
    kelas: KelasKuliah,
    Valid(form): Valid<StoreStudentInput>,
) -> laravel::Result<Redirect> {
    let mhs = match Mahasiswa::query()
        .filter(Mahasiswa::nim.eq(form.nim.trim()))
        .first()
        .await?
    {
        Some(existing) => existing,
        None => {
            create!(Mahasiswa {
                nim: form.nim.trim(),
                nama: form.nama.trim(),
                angkatan: form.angkatan.unwrap_or(2024),
            })
            .await?
        }
    };

    db::table("kelas_mahasiswas")
        .insert_or_ignore([values! { kelas_kuliah_id: kelas.id, mahasiswa_id: mhs.id }])
        .await?;

    Ok(Redirect::back().with("status", "Mahasiswa ditambahkan ke kelas."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ScoreEntry {
    pub mahasiswa_id: i64,
    pub rps_penilaian_id: i64,
    pub skor: f64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveScoresInput {
    pub entries: Vec<ScoreEntry>,
}

pub async fn save_scores(
    _user: Authenticated<User>,
    kelas: KelasKuliah,
    Valid(form): Valid<SaveScoresInput>,
) -> laravel::Result<Redirect> {
    for entry in form.entries {
        let clamped = entry.skor.clamp(0.0, 100.0);
        let existing = NilaiMahasiswa::query()
            .filter(
                NilaiMahasiswa::kelas_kuliah_id.eq(kelas.id)
                    & NilaiMahasiswa::mahasiswa_id.eq(entry.mahasiswa_id)
                    & NilaiMahasiswa::rps_penilaian_id.eq(entry.rps_penilaian_id),
            )
            .first()
            .await?;

        if let Some(mut row) = existing {
            laravel::model::update!(row { skor: clamped }).await?;
        } else {
            create!(NilaiMahasiswa {
                kelas_kuliah_id: kelas.id,
                mahasiswa_id: entry.mahasiswa_id,
                rps_penilaian_id: entry.rps_penilaian_id,
                skor: clamped,
                catatan: None::<String>,
            })
            .await?;
        }
    }

    Ok(Redirect::back().with("status", "Nilai mahasiswa & ketercapaian CPMK/CPL diperbarui."))
}

fn grade_letter(score: f64) -> &'static str {
    if score >= 85.0 {
        "A"
    } else if score >= 80.0 {
        "AB"
    } else if score >= 70.0 {
        "B"
    } else if score >= 65.0 {
        "BC"
    } else if score >= 55.0 {
        "C"
    } else if score >= 40.0 {
        "D"
    } else {
        "E"
    }
}
