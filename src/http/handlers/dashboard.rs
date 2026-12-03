use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::models::{
    BahanAjar, BahanKajian, Cpl, Cpmk, KelasKuliah, Mahasiswa, MataKuliah, ModulAjar, NilaiMahasiswa, ProdiProfile,
    ProfilLulusan, RpsDocument, RpsPenilaian, RpsTemplate, SubCpmk, User,
};

#[derive(Serialize)]
pub struct CplAchievementRow {
    pub cpl_id: i64,
    pub kode: String,
    pub kategori: String,
    pub deskripsi: String,
    pub total_mk: usize,
    pub rata_rata_nilai: Option<f64>,
    pub jumlah_nilai: usize,
}

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let prodi = ProdiProfile::query().first().await?;
    let pl_count = ProfilLulusan::query().count().await?;
    let cpl_count = Cpl::query().count().await?;
    let bk_count = BahanKajian::query().count().await?;
    let mk_count = MataKuliah::query().count().await?;
    let cpmk_count = Cpmk::query().count().await?;
    let sub_cpmk_count = SubCpmk::query().count().await?;
    let rps_count = RpsDocument::query().count().await?;
    let template_count = RpsTemplate::query().count().await?;
    let modul_count = ModulAjar::query().count().await?;
    let bahan_count = BahanAjar::query().count().await?;
    let kelas_count = KelasKuliah::query().count().await?;
    let mhs_count = Mahasiswa::query().count().await?;

    let cpl_summary = compute_cpl_summary().await?;

    let mks = MataKuliah::query()
        .order_by(MataKuliah::semester.asc())
        .order_by(MataKuliah::kode.asc())
        .get()
        .await?;
    let total_sks: i32 = mks.iter().map(|m| m.sks).sum();

    let recent_rps = RpsDocument::query()
        .order_by(RpsDocument::updated_at.desc())
        .limit(5)
        .get()
        .await?;
    let mk_map: HashMap<i64, MataKuliah> = mks.into_iter().map(|m| (m.id, m)).collect();
    let recent_rps_views: Vec<_> = recent_rps
        .into_iter()
        .map(|r| {
            let mk = mk_map.get(&r.mata_kuliah_id);
            serde_json::json!({
                "id": r.id,
                "status": r.status,
                "tahun_ajaran": r.tahun_ajaran,
                "semester_label": r.semester_label,
                "mk_kode": mk.map(|m| m.kode.as_str()).unwrap_or("-"),
                "mk_nama": mk.map(|m| m.nama.as_str()).unwrap_or("-"),
                "semester": mk.map(|m| m.semester).unwrap_or(1),
            })
        })
        .collect();

    Ok(inertia::render(
        "Dashboard",
        props! {
            prodi,
            user => &*user,
            stats => serde_json::json!({
                "pl": pl_count,
                "cpl": cpl_count,
                "bk": bk_count,
                "mk": mk_count,
                "total_sks": total_sks,
                "cpmk": cpmk_count,
                "sub_cpmk": sub_cpmk_count,
                "rps": rps_count,
                "templates": template_count,
                "modul": modul_count,
                "bahan": bahan_count,
                "kelas": kelas_count,
                "mahasiswa": mhs_count,
            }),
            cpl_summary,
            recent_rps => recent_rps_views,
        },
    ))
}

#[derive(db::FromRow)]
struct CplMkRow {
    cpl_id: i64,
    mata_kuliah_id: i64,
}

pub async fn compute_cpl_summary() -> laravel::Result<Vec<CplAchievementRow>> {
    let cpls = Cpl::query().order_by(Cpl::urutan.asc()).get().await?;
    let cpl_mk: Vec<CplMkRow> = db::table("cpl_mk_mappings")
        .select(["cpl_id", "mata_kuliah_id"])
        .filter(col("cpl_id").is_not_null())
        .get()
        .await?;

    let cpmks = Cpmk::all().await?;
    let penilaians = RpsPenilaian::all().await?;
    let rps_docs = RpsDocument::all().await?;
    let nilais = NilaiMahasiswa::all().await?;

    let rps_to_mk: HashMap<i64, i64> = rps_docs.into_iter().map(|r| (r.id, r.mata_kuliah_id)).collect();
    let cpmk_to_cpl: HashMap<i64, i64> = cpmks.into_iter().map(|c| (c.id, c.cpl_id)).collect();
    let pen_map: HashMap<i64, RpsPenilaian> = penilaians.into_iter().map(|p| (p.id, p)).collect();

    // Map cpl_id -> Vec<(weighted_score, weight)>
    let mut cpl_scores: HashMap<i64, (f64, f64, usize)> = HashMap::new();
    for n in nilais {
        if let Some(pen) = pen_map.get(&n.rps_penilaian_id) {
            let mut target_cpl: Option<i64> = pen.cpmk_id.and_then(|cid| cpmk_to_cpl.get(&cid).copied());
            if target_cpl.is_none()
                && let Some(&mk_id) = rps_to_mk.get(&pen.rps_document_id)
            {
                target_cpl = cpl_mk.iter().find(|m| m.mata_kuliah_id == mk_id).map(|m| m.cpl_id);
            }
            if let Some(cpl_id) = target_cpl {
                let w = pen.bobot_persen.max(1.0);
                let entry = cpl_scores.entry(cpl_id).or_insert((0.0, 0.0, 0));
                entry.0 += n.skor * w;
                entry.1 += w;
                entry.2 += 1;
            }
        }
    }

    let mut rows = Vec::with_capacity(cpls.len());
    for cpl in cpls {
        let total_mk = cpl_mk.iter().filter(|m| m.cpl_id == cpl.id).count();
        let (avg, count) = match cpl_scores.get(&cpl.id) {
            Some((sum_w, total_w, cnt)) if *total_w > 0.0 => (Some((sum_w / total_w * 100.0).round() / 100.0), *cnt),
            _ => (None, 0),
        };
        rows.push(CplAchievementRow {
            cpl_id: cpl.id,
            kode: cpl.kode,
            kategori: cpl.kategori,
            deskripsi: cpl.deskripsi,
            total_mk,
            rata_rata_nilai: avg,
            jumlah_nilai: count,
        });
    }

    Ok(rows)
}
