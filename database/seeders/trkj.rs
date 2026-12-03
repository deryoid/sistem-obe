use std::collections::HashMap;

use laravel::db::{self, seeder, values};
use laravel::model::{create, update};
use serde::Deserialize;
use serde_json::json;

use crate::models::{
    BahanAjar, BahanKajian, Cpl, CplStandar, Cpmk, KelasKuliah, Mahasiswa, MataKuliah, ModulAjar, NilaiMahasiswa,
    ProdiProfile, ProfilLulusan, Role, RpsDocument, RpsMinggu, RpsPenilaian, RpsRubrik, RpsTemplate, SubCpmk, User,
};
use crate::services::{docx_analyzer, obe_generator};

const TRKJ_JSON: &str = include_str!("data/trkj_obe.json");
const RPS_LAMA_DOCX: &[u8] = include_bytes!("../../resources/bahan/rps-ganjil/RPS OBE Sistem Operasi Jaringan.docx");
const RPS_BARU_DOCX: &[u8] = include_bytes!("../../resources/bahan/rps-genap/RPS_Multimedia_Revisi.docx");

#[derive(Deserialize)]
struct TrkjSeed {
    prodi: ProdiSeed,
    dosens: Vec<DosenSeed>,
    profil_lulusans: Vec<PlSeed>,
    cpl_standars: Vec<StandarSeed>,
    cpls: Vec<CplSeed>,
    pl_cpl_mappings: Vec<PlCplSeed>,
    cpl_standar_mappings: Vec<CplStandarSeed>,
    bahan_kajians: Vec<BkSeed>,
    cpl_bk_mappings: Vec<CplBkSeed>,
    mata_kuliahs: Vec<MkSeed>,
    bk_mk_mappings: Vec<BkMkSeed>,
    cpl_mk_mappings: Vec<CplMkSeed>,
    cpmks: Vec<CpmkSeed>,
    cpmk_mk_mappings: Vec<CpmkMkSeed>,
    sub_cpmks: Vec<SubCpmkSeed>,
}

#[derive(Deserialize)]
struct ProdiSeed {
    institusi: String,
    jurusan: String,
    nama: String,
    kode: String,
    jenjang: String,
    gelar: String,
    sk_pembukaan: String,
    akreditasi: String,
    alamat: String,
    website: String,
    kurikulum_nama: String,
    tahun_kurikulum: i32,
    visi: String,
    misi: Vec<String>,
    tujuan: Vec<String>,
}

#[derive(Deserialize)]
struct DosenSeed {
    name: String,
    nip: String,
    jabatan: String,
    role: String,
}

#[derive(Deserialize)]
struct PlSeed {
    kode: String,
    deskripsi: String,
    profesi_skkni: String,
    kategori: String,
    sumber: String,
}

#[derive(Deserialize)]
struct StandarSeed {
    kode: String,
    kategori: String,
    deskripsi: String,
    sumber: String,
}

#[derive(Deserialize)]
struct CplSeed {
    kode: String,
    kategori: String,
    deskripsi: String,
    sumber_dasar: String,
    referensi_sndikti: String,
}

#[derive(Deserialize)]
struct PlCplSeed {
    cpl_kode: String,
    pl_kode: String,
}

#[derive(Deserialize)]
struct CplStandarSeed {
    cpl_kode: String,
    standar_kode: String,
}

#[derive(Deserialize)]
struct BkSeed {
    kode: String,
    nama: String,
    kelompok: String,
    deskripsi: String,
    referensi: String,
    sifat: String,
}

#[derive(Deserialize)]
struct CplBkSeed {
    cpl_kode: String,
    bk_kode: String,
}

#[derive(Deserialize)]
struct MkSeed {
    kode: String,
    nama: String,
    nama_en: String,
    sks: i32,
    sks_teori: i32,
    sks_praktik: i32,
    semester: i32,
    sifat: String,
    penyelenggara: String,
    bidang_iabee: String,
}

#[derive(Deserialize)]
struct BkMkSeed {
    mk_kode: String,
    bk_kode: String,
}

#[derive(Deserialize)]
struct CplMkSeed {
    mk_kode: String,
    cpl_kode: String,
    bobot_kontribusi: i32,
}

#[derive(Deserialize)]
struct CpmkSeed {
    kode: String,
    cpl_kode: String,
    deskripsi: String,
}

#[derive(Deserialize)]
struct CpmkMkSeed {
    cpmk_kode: String,
    mk_kode: String,
}

#[derive(Deserialize)]
struct SubCpmkSeed {
    mk_kode: String,
    cpmk_kode: String,
    kode: String,
    uraian: String,
    urutan: i32,
}

/// Seeds the complete Politala D4 TRKJ OBE curriculum, official RPS templates, and sample RPS/assessments.
#[seeder(without_events)]
pub async fn trkj() -> laravel::Result<()> {
    let data: TrkjSeed = serde_json::from_str(TRKJ_JSON)
        .map_err(|e| laravel::Error::msg(format!("Gagal membaca trkj_obe.json: {e}")))?;

    seed_users(&data.dosens).await?;
    seed_prodi(&data.prodi).await?;
    let pl_ids = seed_pls(&data.profil_lulusans).await?;
    let std_ids = seed_cpl_standars(&data.cpl_standars).await?;
    let cpl_ids = seed_cpls(&data.cpls).await?;
    seed_pl_cpl(&data.pl_cpl_mappings, &pl_ids, &cpl_ids).await?;
    seed_cpl_standar(&data.cpl_standar_mappings, &cpl_ids, &std_ids).await?;
    let bk_ids = seed_bahan_kajians(&data.bahan_kajians).await?;
    seed_cpl_bk(&data.cpl_bk_mappings, &cpl_ids, &bk_ids).await?;
    let mk_ids = seed_mata_kuliahs(&data.mata_kuliahs).await?;
    seed_bk_mk(&data.bk_mk_mappings, &bk_ids, &mk_ids).await?;
    seed_cpl_mk(&data.cpl_mk_mappings, &cpl_ids, &mk_ids).await?;
    let cpmk_ids = seed_cpmks(&data.cpmks, &cpl_ids).await?;
    seed_cpmk_mk(&data.cpmk_mk_mappings, &cpmk_ids, &mk_ids).await?;
    seed_sub_cpmks(&data.sub_cpmks, &mk_ids, &cpmk_ids).await?;

    let (tpl_lama_id, tpl_baru_id) = seed_templates().await?;
    seed_sample_rps_and_assessments(&mk_ids, &cpmk_ids, tpl_lama_id, tpl_baru_id).await?;

    Ok(())
}

async fn seed_users(dosens: &[DosenSeed]) -> laravel::Result<()> {
    if User::query()
        .filter(User::email.eq("admin@trkj.politala.ac.id"))
        .first()
        .await?
        .is_none()
    {
        create!(User {
            name: "Admin Prodi TRKJ",
            email: "admin@trkj.politala.ac.id",
            email_verified_at: laravel::now(),
            password: "password",
            role: Role::Admin,
            nip: Some("0000000001".to_string()),
            jabatan: Some("Admin Program Studi D4 TRKJ".to_string()),
            ttd_path: None::<String>,
        })
        .await?;
    }

    if User::query()
        .filter(User::email.eq("dosen@trkj.politala.ac.id"))
        .first()
        .await?
        .is_none()
    {
        create!(User {
            name: "Eka Wahyu Sholeha, M.Kom.",
            email: "dosen@trkj.politala.ac.id",
            email_verified_at: laravel::now(),
            password: "password",
            role: Role::Dosen,
            nip: Some("199608252022032005".to_string()),
            jabatan: Some("Dosen Pengampu TRKJ".to_string()),
            ttd_path: None::<String>,
        })
        .await?;
    }

    for d in dosens {
        let slug = d
            .name
            .split(',')
            .next()
            .unwrap_or(&d.name)
            .to_lowercase()
            .replace(|c: char| !c.is_ascii_alphanumeric(), ".")
            .trim_matches('.')
            .to_string();
        let email = format!("{slug}@trkj.politala.ac.id");
        let existing = match User::query().filter(User::email.eq(email.clone())).first().await? {
            Some(u) => Some(u),
            None if email == "dewi.indra.anggraeni@trkj.politala.ac.id" => {
                User::query()
                    .filter(User::email.eq("dewi.indra.anggraini@trkj.politala.ac.id"))
                    .first()
                    .await?
            }
            None => None,
        };

        if let Some(mut existing_user) = existing {
            if existing_user.nip.as_deref() != Some(d.nip.as_str()) {
                update!(existing_user {
                    name: d.name.clone(),
                    nip: Some(d.nip.clone()),
                    jabatan: Some(d.jabatan.clone()),
                })
                .await?;
            }
        } else {
            let role = if d.role == "admin" { Role::Admin } else { Role::Dosen };
            create!(User {
                name: d.name.clone(),
                email,
                email_verified_at: laravel::now(),
                password: "password",
                role,
                nip: Some(d.nip.clone()),
                jabatan: Some(d.jabatan.clone()),
                ttd_path: None::<String>,
            })
            .await?;
        }
    }

    Ok(())
}

async fn seed_prodi(p: &ProdiSeed) -> laravel::Result<()> {
    if ProdiProfile::query()
        .filter(ProdiProfile::kode.eq(p.kode.clone()))
        .first()
        .await?
        .is_none()
    {
        create!(ProdiProfile {
            institusi: p.institusi.clone(),
            jurusan: p.jurusan.clone(),
            nama: p.nama.clone(),
            kode: p.kode.clone(),
            jenjang: p.jenjang.clone(),
            gelar: p.gelar.clone(),
            sk_pembukaan: Some(p.sk_pembukaan.clone()),
            akreditasi: Some(p.akreditasi.clone()),
            alamat: Some(p.alamat.clone()),
            website: Some(p.website.clone()),
            kurikulum_nama: p.kurikulum_nama.clone(),
            tahun_kurikulum: p.tahun_kurikulum,
            visi: p.visi.clone(),
            misi_json: json!(p.misi),
            tujuan_json: json!(p.tujuan),
        })
        .await?;
    }

    Ok(())
}

async fn seed_pls(items: &[PlSeed]) -> laravel::Result<HashMap<String, i64>> {
    for (idx, item) in items.iter().enumerate() {
        if ProfilLulusan::query()
            .filter(ProfilLulusan::kode.eq(item.kode.clone()))
            .first()
            .await?
            .is_none()
        {
            create!(ProfilLulusan {
                kode: item.kode.clone(),
                profesi_skkni: item.profesi_skkni.clone(),
                deskripsi: item.deskripsi.clone(),
                kategori: item.kategori.clone(),
                sumber: item.sumber.clone(),
                urutan: (idx + 1) as i32,
            })
            .await?;
        }
    }
    let rows = ProfilLulusan::all().await?;
    Ok(rows.into_iter().map(|r| (r.kode, r.id)).collect())
}

async fn seed_cpl_standars(items: &[StandarSeed]) -> laravel::Result<HashMap<String, i64>> {
    let existing = CplStandar::all().await?;
    if existing.is_empty() {
        for item in items {
            create!(CplStandar {
                kode: item.kode.clone(),
                kategori: item.kategori.clone(),
                deskripsi: item.deskripsi.clone(),
                sumber: item.sumber.clone(),
            })
            .await?;
        }
    }
    let rows = CplStandar::all().await?;
    Ok(rows.into_iter().map(|r| (r.kode, r.id)).collect())
}

async fn seed_cpls(items: &[CplSeed]) -> laravel::Result<HashMap<String, i64>> {
    for (idx, item) in items.iter().enumerate() {
        if Cpl::query()
            .filter(Cpl::kode.eq(item.kode.clone()))
            .first()
            .await?
            .is_none()
        {
            create!(Cpl {
                kode: item.kode.clone(),
                kategori: item.kategori.clone(),
                deskripsi: item.deskripsi.clone(),
                sumber_dasar: Some(item.sumber_dasar.clone()),
                referensi_sndikti: Some(item.referensi_sndikti.clone()),
                urutan: (idx + 1) as i32,
            })
            .await?;
        }
    }
    let rows = Cpl::all().await?;
    Ok(rows.into_iter().map(|r| (r.kode, r.id)).collect())
}

async fn seed_pl_cpl(
    items: &[PlCplSeed],
    pl_ids: &HashMap<String, i64>,
    cpl_ids: &HashMap<String, i64>,
) -> laravel::Result<()> {
    let rows: Vec<_> = items
        .iter()
        .filter_map(|m| {
            let pl_id = *pl_ids.get(&m.pl_kode)?;
            let cpl_id = *cpl_ids.get(&m.cpl_kode)?;
            Some(values! { profil_lulusan_id: pl_id, cpl_id: cpl_id })
        })
        .collect();
    if !rows.is_empty() {
        db::table("pl_cpl_mappings").insert_or_ignore(rows).await?;
    }

    Ok(())
}

async fn seed_cpl_standar(
    items: &[CplStandarSeed],
    cpl_ids: &HashMap<String, i64>,
    std_ids: &HashMap<String, i64>,
) -> laravel::Result<()> {
    let rows: Vec<_> = items
        .iter()
        .filter_map(|m| {
            let cpl_id = *cpl_ids.get(&m.cpl_kode)?;
            let std_id = *std_ids.get(&m.standar_kode)?;
            Some(values! { cpl_id: cpl_id, cpl_standar_id: std_id })
        })
        .collect();
    if !rows.is_empty() {
        db::table("cpl_standar_mappings").insert_or_ignore(rows).await?;
    }

    Ok(())
}

async fn seed_bahan_kajians(items: &[BkSeed]) -> laravel::Result<HashMap<String, i64>> {
    if BahanKajian::query().count().await? == 0 {
        for item in items {
            create!(BahanKajian {
                kode: item.kode.clone(),
                nama: item.nama.clone(),
                kelompok: Some(item.kelompok.clone()),
                deskripsi: Some(item.deskripsi.clone()),
                referensi: Some(item.referensi.clone()),
                sifat: item.sifat.clone(),
            })
            .await?;
        }
    }
    let rows = BahanKajian::all().await?;
    Ok(rows.into_iter().map(|r| (r.kode, r.id)).collect())
}

async fn seed_cpl_bk(
    items: &[CplBkSeed],
    cpl_ids: &HashMap<String, i64>,
    bk_ids: &HashMap<String, i64>,
) -> laravel::Result<()> {
    let rows: Vec<_> = items
        .iter()
        .filter_map(|m| {
            let cpl_id = *cpl_ids.get(&m.cpl_kode)?;
            let bk_id = *bk_ids.get(&m.bk_kode)?;
            Some(values! { cpl_id: cpl_id, bahan_kajian_id: bk_id })
        })
        .collect();
    if !rows.is_empty() {
        db::table("cpl_bk_mappings").insert_or_ignore(rows).await?;
    }

    Ok(())
}

async fn seed_mata_kuliahs(items: &[MkSeed]) -> laravel::Result<HashMap<String, i64>> {
    let default_dosen = User::query()
        .filter(User::email.eq("dosen@trkj.politala.ac.id"))
        .first()
        .await?
        .map(|u| u.id);

    for item in items {
        if MataKuliah::query()
            .filter(MataKuliah::kode.eq(item.kode.clone()))
            .first()
            .await?
            .is_none()
        {
            create!(MataKuliah {
                kode: item.kode.clone(),
                nama: item.nama.clone(),
                nama_en: Some(item.nama_en.clone()),
                sks: item.sks,
                sks_teori: item.sks_teori,
                sks_praktik: item.sks_praktik,
                semester: item.semester,
                sifat: item.sifat.clone(),
                penyelenggara: item.penyelenggara.clone(),
                bidang_iabee: Some(item.bidang_iabee.clone()),
                deskripsi: None::<String>,
                tujuan: None::<String>,
                dosen_pengampu_id: default_dosen,
            })
            .await?;
        }
    }
    let rows = MataKuliah::all().await?;
    Ok(rows.into_iter().map(|r| (r.kode, r.id)).collect())
}

async fn seed_bk_mk(
    items: &[BkMkSeed],
    bk_ids: &HashMap<String, i64>,
    mk_ids: &HashMap<String, i64>,
) -> laravel::Result<()> {
    let rows: Vec<_> = items
        .iter()
        .filter_map(|m| {
            let bk_id = *bk_ids.get(&m.bk_kode)?;
            let mk_id = *mk_ids.get(&m.mk_kode)?;
            Some(values! { bahan_kajian_id: bk_id, mata_kuliah_id: mk_id })
        })
        .collect();
    if !rows.is_empty() {
        db::table("bk_mk_mappings").insert_or_ignore(rows).await?;
    }

    Ok(())
}

async fn seed_cpl_mk(
    items: &[CplMkSeed],
    cpl_ids: &HashMap<String, i64>,
    mk_ids: &HashMap<String, i64>,
) -> laravel::Result<()> {
    let rows: Vec<_> = items
        .iter()
        .filter_map(|m| {
            let cpl_id = *cpl_ids.get(&m.cpl_kode)?;
            let mk_id = *mk_ids.get(&m.mk_kode)?;
            Some(values! { cpl_id: cpl_id, mata_kuliah_id: mk_id, bobot_kontribusi: m.bobot_kontribusi })
        })
        .collect();
    if !rows.is_empty() {
        db::table("cpl_mk_mappings").insert_or_ignore(rows).await?;
    }

    Ok(())
}

async fn seed_cpmks(items: &[CpmkSeed], cpl_ids: &HashMap<String, i64>) -> laravel::Result<HashMap<String, i64>> {
    for item in items {
        if Cpmk::query()
            .filter(Cpmk::kode.eq(item.kode.clone()))
            .first()
            .await?
            .is_none()
            && let Some(&cpl_id) = cpl_ids.get(&item.cpl_kode)
        {
            create!(Cpmk {
                kode: item.kode.clone(),
                cpl_id,
                deskripsi: item.deskripsi.clone(),
            })
            .await?;
        }
    }
    let rows = Cpmk::all().await?;
    Ok(rows.into_iter().map(|r| (r.kode, r.id)).collect())
}

async fn seed_cpmk_mk(
    items: &[CpmkMkSeed],
    cpmk_ids: &HashMap<String, i64>,
    mk_ids: &HashMap<String, i64>,
) -> laravel::Result<()> {
    let rows: Vec<_> = items
        .iter()
        .filter_map(|m| {
            let cpmk_id = *cpmk_ids.get(&m.cpmk_kode)?;
            let mk_id = *mk_ids.get(&m.mk_kode)?;
            Some(values! { cpmk_id: cpmk_id, mata_kuliah_id: mk_id, bobot_persen: 100.0 })
        })
        .collect();
    if !rows.is_empty() {
        db::table("cpmk_mk_mappings").insert_or_ignore(rows).await?;
    }

    Ok(())
}

async fn seed_sub_cpmks(
    items: &[SubCpmkSeed],
    mk_ids: &HashMap<String, i64>,
    cpmk_ids: &HashMap<String, i64>,
) -> laravel::Result<()> {
    if SubCpmk::query().count().await? == 0 {
        for item in items {
            if let (Some(&mk_id), Some(&cpmk_id)) = (mk_ids.get(&item.mk_kode), cpmk_ids.get(&item.cpmk_kode)) {
                create!(SubCpmk {
                    mata_kuliah_id: mk_id,
                    cpmk_id,
                    kode: item.kode.clone(),
                    uraian: item.uraian.clone(),
                    urutan: item.urutan,
                })
                .await?;
            }
        }
    }

    Ok(())
}

async fn seed_templates() -> laravel::Result<(i64, i64)> {
    let analyzed_lama = docx_analyzer::analyze_docx(RPS_LAMA_DOCX).map_err(laravel::Error::msg)?;
    let lama_schema = serde_json::to_value(&analyzed_lama).unwrap_or_else(|_| json!({}));
    let lama_id = match RpsTemplate::query()
        .filter(RpsTemplate::kode.eq("rps_lama"))
        .first()
        .await?
    {
        Some(mut t) => {
            update!(t {
                semester_type: "ganjil",
                schema_json: lama_schema,
            })
            .await?;
            t.id
        }
        None => {
            let created = create!(RpsTemplate {
                nama: "Template RPS Lama (Ganjil — PjBL & Komponen Penilaian)",
                kode: "rps_lama",
                versi_label: "RPS Lama 2025",
                deskripsi: Some("Format RPS OBE ganjil (contoh: Sistem Operasi Jaringan) dengan struktur tabel komponen penilaian PjBL & Kognitif/Pengetahuan.".to_string()),
                semester_type: "ganjil",
                source_filename: Some("RPS OBE Sistem Operasi Jaringan.docx".to_string()),
                file_path: Some("resources/bahan/rps-ganjil/RPS OBE Sistem Operasi Jaringan.docx".to_string()),
                schema_json: lama_schema,
                is_default: false,
                created_by: None::<i64>,
            })
            .await?;
            created.id
        }
    };

    let analyzed_baru = docx_analyzer::analyze_docx(RPS_BARU_DOCX).map_err(laravel::Error::msg)?;
    let baru_schema = serde_json::to_value(&analyzed_baru).unwrap_or_else(|_| json!({}));
    let baru_id = match RpsTemplate::query()
        .filter(RpsTemplate::kode.eq("rps_baru"))
        .first()
        .await?
    {
        Some(mut t) => {
            update!(t {
                semester_type: "genap",
                schema_json: baru_schema,
            })
            .await?;
            t.id
        }
        None => {
            let created = create!(RpsTemplate {
                nama: "Template RPS Baru (Genap — Formatif/Sumatif + Rubrik & Kisi-Kisi)",
                kode: "rps_baru",
                versi_label: "RPS Baru 2026",
                deskripsi: Some("Format RPS OBE genap terbaru (contoh: Multimedia Revisi 2026) dengan komposisi Kuliah & Praktik Formatif/Sumatif, rubrik sikap, kisi-kisi Tugas/UTS/UAS, serta rubrik kerja & laporan praktikum.".to_string()),
                semester_type: "genap",
                source_filename: Some("RPS_Multimedia_Revisi.docx".to_string()),
                file_path: Some("resources/bahan/rps-genap/RPS_Multimedia_Revisi.docx".to_string()),
                schema_json: baru_schema,
                is_default: true,
                created_by: None::<i64>,
            })
            .await?;
            created.id
        }
    };

    Ok((lama_id, baru_id))
}

async fn seed_sample_rps_and_assessments(
    mk_ids: &HashMap<String, i64>,
    cpmk_ids: &HashMap<String, i64>,
    tpl_lama_id: i64,
    tpl_baru_id: i64,
) -> laravel::Result<()> {
    let dosen_id = User::query()
        .filter(User::email.eq("dosen@trkj.politala.ac.id"))
        .first()
        .await?
        .map(|u| u.id);

    if RpsDocument::query().count().await? > 0 {
        let mut docs = RpsDocument::all().await?;
        for d in &mut docs {
            let Some(mk) = MataKuliah::find(d.mata_kuliah_id).await? else {
                continue;
            };
            // Jika Matematika Diskrit masih draft lama (tanpa rubrik/bobot PDF), muat ulang dari referensi PDF
            if mk.kode == "PEP241202" {
                let rub_cnt = RpsRubrik::query()
                    .filter(RpsRubrik::rps_document_id.eq(d.id))
                    .count()
                    .await?;
                if rub_cnt == 0 {
                    RpsDocument::query().filter(RpsDocument::id.eq(d.id)).delete().await?;
                    continue;
                }
            }

            let is_ganjil = match mk.kode.as_str() {
                "EIK242306" | "PEP241202" => true,
                "EII245304" | "EII245202" => false,
                _ => mk.semester % 2 == 1,
            };
            let target_tpl = if is_ganjil { tpl_lama_id } else { tpl_baru_id };
            let target_sem = if is_ganjil { "Ganjil" } else { "Genap" };
            let target_yr = if is_ganjil { "2025" } else { "2026" };
            let penyusun = d
                .penyusun_rps
                .clone()
                .filter(|s| !s.trim().is_empty())
                .or_else(|| d.dosen_pengampu.clone());

            if d.rps_template_id != target_tpl
                || d.semester_label != target_sem
                || d.tahun_cover.as_deref() != Some(target_yr)
                || d.penyusun_rps.is_none()
            {
                update!(d {
                    rps_template_id: target_tpl,
                    semester_label: target_sem,
                    tahun_cover: Some(target_yr.to_string()),
                    penyusun_rps: penyusun,
                })
                .await?;
            }

            if mk.kode == "EII245304" {
                backfill_template_rubrics(d.id, tpl_baru_id).await?;
            } else {
                let existing_rubriks = RpsRubrik::query()
                    .filter(RpsRubrik::rps_document_id.eq(d.id))
                    .get()
                    .await?;
                let has_copied_mm = existing_rubriks.iter().any(|r| {
                    let s = r.items_json.to_string().to_lowercase();
                    s.contains("design brief") || s.contains("video iklan")
                });
                if existing_rubriks.is_empty() || has_copied_mm {
                    RpsRubrik::query()
                        .filter(RpsRubrik::rps_document_id.eq(d.id))
                        .delete()
                        .await?;
                    seed_mk_rubrics_for_doc(d.id, &mk).await?;
                }
            }
        }
        seed_reference_pdf_rps(mk_ids, cpmk_ids, dosen_id, tpl_lama_id, tpl_baru_id).await?;
        return Ok(());
    }

    // 1. Sample RPS Lama: Sistem Operasi Jaringan (EIK242306)
    if let Some(&soj_id) = mk_ids.get("EIK242306") {
        let cpmk_soj = cpmk_ids.get("CPMK083").copied();
        let rps_soj = create!(RpsDocument {
            mata_kuliah_id: soj_id,
            rps_template_id: tpl_lama_id,
            penyusun_id: dosen_id,
            tahun_ajaran: "2025/2026",
            semester_label: "Ganjil",
            revisi_ke: "00",
            tanggal_pengesahan: Some("20 Februari 2026".to_string()),
            penyusun_rps: Some("Eka Wahyu Sholeha, M.Kom; Budi Styawan, M.Kom".to_string()),
            tahun_cover: Some("2025".to_string()),
            koordinator_mk: Some("Eka Wahyu Sholeha, M.Kom".to_string()),
            dosen_pengampu: Some("Eka Wahyu Sholeha, M.Kom; Budi Styawan, M.Kom".to_string()),
            koordinator_prodi: Some("Ahmad Rusadi Arrahimi, S.Kom., M.Kom".to_string()),
            deskripsi_mk: Some("Mata kuliah Sistem Operasi Jaringan membekali mahasiswa D4 TRKJ dengan kemampuan instalasi, administrasi, manajemen penyimpanan, keamanan user/group, serta troubleshooting sistem operasi jaringan berbasis Linux Server.".to_string()),
            tujuan_mk: Some("Menghasilkan lulusan yang mampu mengimplementasikan instalasi, administrasi, manajemen, dan troubleshooting sistem operasi jaringan untuk mendukung layanan infrastruktur TI.".to_string()),
            pustaka_utama: Some("[1] Tanenbaum, Modern Operating Systems\n[2] Nemeth et al., UNIX and Linux System Administration Handbook".to_string()),
            pustaka_pendukung: Some("[3] Dokumentasi Resmi Ubuntu Server & Debian Administration".to_string()),
            media_pembelajaran: Some("VirtualBox / Proxmox VE, Ubuntu Server LTS, Terminal SSH, LMS Politala".to_string()),
            team_teaching: Some("Eka Wahyu Sholeha, M.Kom, Budi Styawan, M.Kom".to_string()),
            status: "final",
            extra_json: json!({"template_style": "rps_lama"}),
        })
        .await?;

        let soj_weeks = [
            (
                "1",
                false,
                "Sub-CPMK083.1: Menjelaskan jenis-jenis Sistem Operasi Jaringan",
                "Jenis-jenis Sistem Operasi Jaringan",
                "Ceramah & Diskusi",
                4.0,
            ),
            (
                "2",
                false,
                "Sub-CPMK083.2: Melakukan Instalasi Linux Server",
                "Instalasi Linux Server",
                "Praktikum Terbimbing",
                4.0,
            ),
            (
                "3",
                false,
                "Sub-CPMK083.3: Mempraktikkan Konfigurasi IP dan Repository Linux",
                "Konfigurasi IP & Repository",
                "Praktikum Terbimbing",
                4.0,
            ),
            (
                "4",
                false,
                "Sub-CPMK083.4: Mempraktikkan Shell Scripting Otomatisasi",
                "Shell Scripting",
                "Praktikum & Tugas",
                4.0,
            ),
            (
                "5",
                false,
                "Sub-CPMK083.5: Memahami Proses dan Penjadwalan pada Sistem Operasi",
                "Proses dan Penjadwalan",
                "Case Method",
                4.0,
            ),
            (
                "6",
                false,
                "Sub-CPMK083.6: Menjelaskan dan Mempraktikkan Backup Data Linux Server",
                "Backup Data Linux Server",
                "Praktikum Terbimbing",
                4.0,
            ),
            (
                "7",
                false,
                "Sub-CPMK083.7: Mempraktikkan Manajemen Media Penyimpanan & Partisi",
                "Manajemen Penyimpanan",
                "Praktikum Terbimbing",
                4.0,
            ),
            (
                "8",
                true,
                "Ujian Tengah Semester (UTS)",
                "Evaluasi Materi Pertemuan 1-7",
                "Tes Tertulis",
                15.0,
            ),
            (
                "9-11",
                false,
                "Sub-CPMK083.8: Manajemen User, Group, Kuota, dan Backup Jaringan",
                "User, Group, Kuota & Backup Jaringan",
                "Praktikum & Studi Kasus",
                8.0,
            ),
            (
                "12-13",
                false,
                "Sub-CPMK083.9: Troubleshooting Sistem Operasi dan Layanan Jaringan",
                "Troubleshooting SOJ",
                "Case Method",
                4.5,
            ),
            (
                "14-15",
                false,
                "Sub-CPMK083.10: Implementasi Layanan Infrastruktur Terintegrasi (Project)",
                "Project Akhir SOJ",
                "Project Based Learning",
                30.0,
            ),
            (
                "16",
                true,
                "Ujian Akhir Semester (UAS)",
                "Evaluasi Akhir & Presentasi Project",
                "Tes Tertulis & Presentasi",
                14.5,
            ),
        ];

        for (idx, (minggu, is_ujian, sub_txt, kajian, metode, bobot)) in soj_weeks.iter().enumerate() {
            create!(RpsMinggu {
                rps_document_id: rps_soj.id,
                sub_cpmk_id: None::<i64>,
                cpmk_id: cpmk_soj,
                minggu_ke: (*minggu).to_string(),
                urutan: (idx + 1) as i32,
                is_ujian: *is_ujian,
                kemampuan_akhir: (*sub_txt).to_string(),
                bahan_kajian: Some((*kajian).to_string()),
                bentuk_pembelajaran: Some("Teori & Praktikum".to_string()),
                metode_pembelajaran: Some((*metode).to_string()),
                modalitas: Some("Luring".to_string()),
                alokasi_waktu: Some("1x3x50 menit, 1x3x60 menit, 1x3x60 menit".to_string()),
                pengalaman_belajar: Some(format!("Mahasiswa mengerjakan praktikum dan kajian mengenai {kajian}.")),
                kriteria_penilaian: Some(
                    "Ketepatan konfigurasi, pemahaman konsep, dan kelengkapan laporan.".to_string()
                ),
                indikator_penilaian: Some(format!("Mahasiswa mampu menyelesaikan target capaian {kajian}.")),
                bobot_mingguan_json: json!({"bobot": bobot}),
                bobot_persen: *bobot,
                referensi: Some("[1], [2], [3]".to_string()),
            })
            .await?;
        }

        for (idx, (kat, bentuk, komp, bobot, ket)) in [
            (
                "Project Base Learning",
                "Partisipasi",
                "Aktivitas Partisipatif",
                30.0,
                "Keterlibatan aktif mahasiswa dalam praktikum dan diskusi teknis.",
            ),
            (
                "Project Base Learning",
                "Observasi",
                "Hasil Proyek",
                30.0,
                "Implementasi proyek sistem operasi jaringan terintegrasi.",
            ),
            (
                "Kognitif/Pengetahuan",
                "Penugasan",
                "Tugas",
                10.0,
                "Evaluasi pemahaman bertahap konsep dan praktik dasar SOJ.",
            ),
            (
                "Kognitif/Pengetahuan",
                "Tes Tulis",
                "UTS",
                15.0,
                "Evaluasi tengah semester konsep dasar dan instalasi Linux Server.",
            ),
            (
                "Kognitif/Pengetahuan",
                "Tes Tulis",
                "UAS",
                15.0,
                "Evaluasi analisis lanjutan, integrasi layanan, dan troubleshooting.",
            ),
        ]
        .iter()
        .enumerate()
        {
            create!(RpsPenilaian {
                rps_document_id: rps_soj.id,
                cpmk_id: cpmk_soj,
                kategori: (*kat).to_string(),
                bentuk_penilaian: (*bentuk).to_string(),
                komponen: (*komp).to_string(),
                bobot_persen: *bobot,
                tahap_penilaian: Some("Perkuliahan, UTS, UAS".to_string()),
                teknik_penilaian: Some((*bentuk).to_string()),
                instrumen: Some("Rubrik & Tes".to_string()),
                kriteria: Some((*ket).to_string()),
                keterangan: Some((*ket).to_string()),
                urutan: (idx + 1) as i32,
            })
            .await?;
        }
        if let Some(mk_soj) = MataKuliah::find(soj_id).await? {
            seed_mk_rubrics_for_doc(rps_soj.id, &mk_soj).await?;
        }
    }

    // 2. Sample RPS Baru: Multimedia (EII245304)
    if let Some(&mm_id) = mk_ids.get("EII245304") {
        let cpmk_mm = cpmk_ids.get("CPMK025").copied();
        let rps_mm = create!(RpsDocument {
            mata_kuliah_id: mm_id,
            rps_template_id: tpl_baru_id,
            penyusun_id: dosen_id,
            tahun_ajaran: "2025/2026",
            semester_label: "Genap",
            revisi_ke: "01",
            tanggal_pengesahan: Some("13 Agustus 2026".to_string()),
            penyusun_rps: Some("Eka Wahyu Sholeha, M.Kom".to_string()),
            tahun_cover: Some("2026".to_string()),
            koordinator_mk: Some("Eka Wahyu Sholeha, M.Kom".to_string()),
            dosen_pengampu: Some("Eka Wahyu Sholeha, M.Kom".to_string()),
            koordinator_prodi: Some("Ahmad Rusadi Arrahimi, S.Kom., M.Kom".to_string()),
            deskripsi_mk: Some("Mata kuliah Multimedia membahas prinsip dan praktik komunikasi visual secara teknis dan non-teknis meliputi desain grafis, design brief, poster, logo & packaging, infografis, serta produksi dan pasca produksi video digital.".to_string()),
            tujuan_mk: Some("Membekali mahasiswa kemampuan mengomunikasikan gagasan secara visual melalui produk desain grafis dan produksi video berbasis studi kasus industri.".to_string()),
            pustaka_utama: Some("[1] Robin Williams, The Non-Designer's Design Book\n[2] Ellen Lupton, Thinking with Type".to_string()),
            pustaka_pendukung: Some("[3] Dokumentasi Affinity Designer/Photo & DaVinci Resolve / Premiere Pro".to_string()),
            media_pembelajaran: Some("Affinity Suite, Perangkat Lunak Video Editing, PC Lab Multimedia, Proyektor".to_string()),
            team_teaching: Some("Eka Wahyu Sholeha, M.Kom".to_string()),
            status: "final",
            extra_json: json!({"template_style": "rps_baru"}),
        })
        .await?;

        let subs = SubCpmk::query()
            .filter(SubCpmk::mata_kuliah_id.eq(mm_id))
            .order_by(SubCpmk::urutan.asc())
            .get()
            .await?;

        for (idx, sub) in subs.iter().take(12).enumerate() {
            let week = if idx >= 7 { idx + 2 } else { idx + 1 };
            create!(RpsMinggu {
                rps_document_id: rps_mm.id,
                sub_cpmk_id: Some(sub.id),
                cpmk_id: Some(sub.cpmk_id),
                minggu_ke: week.to_string(),
                urutan: week as i32,
                is_ujian: false,
                kemampuan_akhir: format!("{}: {}", sub.kode, sub.uraian),
                bahan_kajian: Some(sub.uraian.replace("Mahasiswa mampu ", "")),
                bentuk_pembelajaran: Some("Kuliah, Praktikum".to_string()),
                metode_pembelajaran: Some(
                    if idx % 2 == 0 {
                        "Case Method"
                    } else {
                        "Project Based Learning"
                    }
                    .to_string()
                ),
                modalitas: Some("Luring".to_string()),
                alokasi_waktu: Some("1x3x50 menit, 1x3x60 menit, 1x3x60 menit".to_string()),
                pengalaman_belajar: Some(format!("Mahasiswa mempraktikkan {}", sub.uraian.to_lowercase())),
                kriteria_penilaian: Some(
                    "Ketepatan prinsip desain/produksi, kerapihan teknis, dan kreativitas.".to_string()
                ),
                indikator_penilaian: Some(sub.uraian.clone()),
                bobot_mingguan_json: json!({"sikap": 0.4, "tugas": 1.25, "kerja": 2.0, "laporan": 0.4}),
                bobot_persen: 4.17,
                referensi: Some("[1], [2], [3]".to_string()),
            })
            .await?;
        }
        create!(RpsMinggu {
            rps_document_id: rps_mm.id,
            sub_cpmk_id: None::<i64>,
            cpmk_id: cpmk_mm,
            minggu_ke: "8-9",
            urutan: 8,
            is_ujian: true,
            kemampuan_akhir: "UTS dan Ujian Praktikum Desain Grafis".to_string(),
            bahan_kajian: Some("Evaluasi desain grafis, design brief, poster, logo".to_string()),
            bentuk_pembelajaran: Some("Evaluasi".to_string()),
            metode_pembelajaran: Some("Tes Tertulis & Observasi Unjuk Kerja".to_string()),
            modalitas: Some("Luring".to_string()),
            alokasi_waktu: Some("2x3x50 menit".to_string()),
            pengalaman_belajar: Some("Mahasiswa menyelesaikan ujian teori dan praktik desain studi kasus.".to_string()),
            kriteria_penilaian: Some("Skor minimal rata-rata sumatif >= 50".to_string()),
            indikator_penilaian: Some("Karya desain sesuai brief dan analisis soal tepat.".to_string()),
            bobot_mingguan_json: json!({"uts": 15.0, "uts_praktikum": 10.0}),
            bobot_persen: 25.0,
            referensi: Some("[1], [2]".to_string()),
        })
        .await?;
        create!(RpsMinggu {
            rps_document_id: rps_mm.id,
            sub_cpmk_id: None::<i64>,
            cpmk_id: cpmk_mm,
            minggu_ke: "17-18",
            urutan: 17,
            is_ujian: true,
            kemampuan_akhir: "UAS dan UAS Praktikum Produksi Video".to_string(),
            bahan_kajian: Some("Evaluasi prinsip video, storyboard, editing iklan & studi kasus".to_string()),
            bentuk_pembelajaran: Some("Evaluasi".to_string()),
            metode_pembelajaran: Some("Tes Tertulis & Observasi Unjuk Kerja".to_string()),
            modalitas: Some("Luring".to_string()),
            alokasi_waktu: Some("2x3x50 menit".to_string()),
            pengalaman_belajar: Some("Mahasiswa menyelesaikan ujian teori dan karya video akhir.".to_string()),
            kriteria_penilaian: Some("Skor minimal rata-rata sumatif >= 50".to_string()),
            indikator_penilaian: Some("Video sesuai naskah, storyboard, dan sinkronisasi audio-visual.".to_string()),
            bobot_mingguan_json: json!({"uas": 15.0, "uas_praktikum": 10.0}),
            bobot_persen: 25.0,
            referensi: Some("[3]".to_string()),
        })
        .await?;

        let mut mm_penilaians = Vec::new();
        for (idx, (kat, bentuk, komp, bobot, ket)) in [
            ("Kuliah", "Formatif", "Sikap", 5.0, "Kehadiran 50% dan Keaktifan 50%"),
            ("Kuliah", "Sumatif", "Tugas", 15.0, "Rata-rata skor sumatif minimal 50"),
            ("Kuliah", "Sumatif", "UTS", 15.0, "Tes tertulis tengah semester"),
            ("Kuliah", "Sumatif", "UAS", 15.0, "Tes tertulis akhir semester"),
            (
                "Praktik",
                "Formatif",
                "Kerja",
                25.0,
                "Observasi unjuk kerja di laboratorium",
            ),
            (
                "Praktik",
                "Formatif",
                "Laporan Praktikum",
                5.0,
                "Kelengkapan struktur & pembahasan laporan",
            ),
            (
                "Praktik",
                "Sumatif",
                "UTS Praktikum",
                10.0,
                "Rata-rata skor sumatif minimal 50",
            ),
            (
                "Praktik",
                "Sumatif",
                "UAS Praktikum",
                10.0,
                "Ujian praktik akhir produksi video",
            ),
        ]
        .iter()
        .enumerate()
        {
            let p = create!(RpsPenilaian {
                rps_document_id: rps_mm.id,
                cpmk_id: cpmk_mm,
                kategori: (*kat).to_string(),
                bentuk_penilaian: (*bentuk).to_string(),
                komponen: (*komp).to_string(),
                bobot_persen: *bobot,
                tahap_penilaian: Some("Perkuliahan, Tengah Semester, Akhir Semester".to_string()),
                teknik_penilaian: Some((*bentuk).to_string()),
                instrumen: Some("Rubrik & Kisi-kisi Soal".to_string()),
                kriteria: Some((*ket).to_string()),
                keterangan: Some((*ket).to_string()),
                urutan: (idx + 1) as i32,
            })
            .await?;
            mm_penilaians.push(p);
        }

        // Backfill ALL 7 Rubrik & Kisi-kisi from analyzed RPS Baru template
        backfill_template_rubrics(rps_mm.id, tpl_baru_id).await?;

        // Sample Modul Ajar & Bahan Ajar
        create!(ModulAjar {
            rps_document_id: rps_mm.id,
            sub_cpmk_id: subs.first().map(|s| s.id),
            created_by: dosen_id,
            pertemuan_ke: 1,
            judul: "Jobsheet 01: Eksplorasi Prinsip Dasar Desain Grafis & Design Brief",
            jenis: "jobsheet_praktikum",
            tujuan_pembelajaran: Some("Mahasiswa mampu menganalisis prinsip desain (balance, contrast, hierarchy, alignment) dan menyusun design brief profesional.".to_string()),
            alat_bahan: Some("- PC Lab Multimedia\n- Affinity Designer / Figma\n- Template Design Brief".to_string()),
            dasar_teori: Some("Desain grafis yang efektif bertumpu pada kejelasan pesan, keseimbangan komposisi, hierarki tipografi, dan konsistensi identitas visual.".to_string()),
            langkah_kerja: Some("1. Analisis 2 contoh poster promosi produk lokal Tanah Laut.\n2. Identifikasi masalah tipografi dan kontras warna.\n3. Susun dokumen design brief (tujuan, target audiens, tone, deliverable).".to_string()),
            lembar_kerja: Some("Kumpulkan file PDF Design Brief beserta sketsa wireframe layout poster.".to_string()),
            rubrik_evaluasi: Some("Ketepatan analisis prinsip desain (40%), Kelengkapan komponen Design Brief (40%), Kerapihan presentasi (20%).".to_string()),
            referensi_google_json: json!([]),
        })
        .await?;

        create!(BahanAjar {
            rps_document_id: rps_mm.id,
            sub_cpmk_id: subs.first().map(|s| s.id),
            created_by: dosen_id,
            judul: "Handout 01: Prinsip Desain Visual & Hierarki Informasi",
            tipe: "handout",
            ringkasan: Some("Panduan ringkas prinsip CRAP (Contrast, Repetition, Alignment, Proximity) untuk mahasiswa TRKJ.".to_string()),
            konten_markdown: Some("# Prinsip Dasar Desain Visual\n\n- **Contrast**: Membedakan elemen utama dan pendukung.\n- **Alignment**: Menjaga keteraturan grid.\n- **Hierarchy**: Mengarahkan fokus pembaca dari headline ke detail.".to_string()),
            sumber_url: Some("https://trkj.politala.ac.id".to_string()),
            sumber_judul: Some("Portal Prodi D4 TRKJ Politala".to_string()),
            referensi_google_json: json!([]),
        })
        .await?;

        // Sample Kelas, Mahasiswa, and Nilai for Stage 6 Achievement Dashboard
        let kelas = create!(KelasKuliah {
            mata_kuliah_id: mm_id,
            rps_document_id: Some(rps_mm.id),
            dosen_id,
            nama_kelas: "TRKJ 5A",
            tahun_akademik: "2025/2026",
            semester_label: "Ganjil",
        })
        .await?;

        let sample_mhs = [
            (
                "2401301001",
                "Aulia Rahmah",
                [92.0, 86.0, 84.0, 88.0, 90.0, 88.0, 85.0, 89.0],
            ),
            (
                "2401301002",
                "Muhammad Rizky",
                [88.0, 80.0, 78.0, 82.0, 86.0, 84.0, 80.0, 84.0],
            ),
            (
                "2401301003",
                "Siti Nurhaliza",
                [95.0, 90.0, 88.0, 91.0, 94.0, 92.0, 90.0, 93.0],
            ),
            (
                "2401301004",
                "Dimas Pratama",
                [80.0, 72.0, 68.0, 74.0, 78.0, 76.0, 72.0, 75.0],
            ),
            (
                "2401301005",
                "Nadia Putri",
                [86.0, 82.0, 79.0, 85.0, 88.0, 85.0, 82.0, 86.0],
            ),
        ];

        for (nim, nama, scores) in sample_mhs {
            let mhs = match Mahasiswa::query().filter(Mahasiswa::nim.eq(nim)).first().await? {
                Some(existing) => existing,
                None => {
                    create!(Mahasiswa {
                        nim,
                        nama,
                        angkatan: 2024,
                    })
                    .await?
                }
            };

            db::table("kelas_mahasiswas")
                .insert_or_ignore([values! { kelas_kuliah_id: kelas.id, mahasiswa_id: mhs.id }])
                .await?;

            for (p_idx, pen) in mm_penilaians.iter().enumerate() {
                let exists = NilaiMahasiswa::query()
                    .filter(
                        NilaiMahasiswa::kelas_kuliah_id.eq(kelas.id)
                            & NilaiMahasiswa::mahasiswa_id.eq(mhs.id)
                            & NilaiMahasiswa::rps_penilaian_id.eq(pen.id),
                    )
                    .first()
                    .await?
                    .is_some();
                if !exists {
                    let skor = scores.get(p_idx).copied().unwrap_or(80.0);
                    create!(NilaiMahasiswa {
                        kelas_kuliah_id: kelas.id,
                        mahasiswa_id: mhs.id,
                        rps_penilaian_id: pen.id,
                        skor,
                        catatan: None::<String>,
                    })
                    .await?;
                }
            }
        }
    }

    seed_reference_pdf_rps(mk_ids, cpmk_ids, dosen_id, tpl_lama_id, tpl_baru_id).await?;
    Ok(())
}

async fn seed_reference_pdf_rps(
    mk_ids: &HashMap<String, i64>,
    cpmk_ids: &HashMap<String, i64>,
    dosen_id: Option<i64>,
    tpl_lama_id: i64,
    tpl_baru_id: i64,
) -> laravel::Result<()> {
    // 3. Matematika Diskrit (PEP241202) — Semester Ganjil (template rps_lama + referensi Matematika Diskrit OBE 2025)
    if let Some(&md_id) = mk_ids.get("PEP241202")
        && RpsDocument::query()
            .filter(RpsDocument::mata_kuliah_id.eq(md_id))
            .first()
            .await?
            .is_none()
    {
        let cpmk_md = cpmk_ids.get("CPMK055").copied();
        let rps_md = create!(RpsDocument {
            mata_kuliah_id: md_id,
            rps_template_id: tpl_lama_id,
            penyusun_id: dosen_id,
            tahun_ajaran: "2025/2026",
            semester_label: "Ganjil",
            revisi_ke: "01",
            tanggal_pengesahan: Some("2025".to_string()),
            penyusun_rps: Some("Arwin Wahyu Saputra, S.Pd., M.Pd.; Liny Mardhiyatirrahmah, M.Pd.; Dewi Indra Anggraeni, M.Pd.".to_string()),
            tahun_cover: Some("2025".to_string()),
            koordinator_mk: Some("Arwin Wahyu Saputra, S.Pd., M.Pd.".to_string()),
            dosen_pengampu: Some("Arwin Wahyu Saputra, S.Pd., M.Pd.; Liny Mardhiyatirrahmah, M.Pd.; Dewi Indra Anggraeni, M.Pd.".to_string()),
            koordinator_prodi: Some("Eka Wahyu Sholeha, M.Kom.".to_string()),
            deskripsi_mk: Some("Matematika Diskrit adalah cabang bidang matematika yang mengkaji objek-objek dan struktur diskrit. Mengingat cara kerja komputer dan jaringan sifatnya adalah diskrit, maka pemahaman dan penerapan terhadap karakteristik objek dan struktur diskrit dalam permasalahan komputer dan jaringan sangatlah penting. Materi utama meliputi Logika Matematika, Himpunan, Kombinatorial, Peluang Diskrit, Relasi dan Fungsi, Aljabar Boolean, Teori Graf, serta Teori Pohon.".to_string()),
            tujuan_mk: Some("Mengaplikasikan konsep dasar logika matematika, teori himpunan, kombinatorial, teori peluang, relasi dan fungsi, aljabar Boolean, teori graf, dan teori pohon dalam bidang komputer jaringan serta kehidupan sehari-hari.".to_string()),
            pustaka_utama: Some("[1]. Rosen, K. (2019). Discrete Mathematics and Its Applications, Eighth Edition. McGraw-Hill Education.\n[2]. Munir, R. (2010). Matematika Diskrit, Edisi 3. Bandung: Penerbit Informatika.".to_string()),
            pustaka_pendukung: Some("[3]. Verstraete, J. (2020). Introduction to Graph Theory. California: University of California.\n[4]. Haggard, Schlipf, & Whitesides. (2006). Discrete Mathematics for Computer Science.".to_string()),
            media_pembelajaran: Some("Papan Tulis, Simulator Gerbang Logika, Graph Visualizer, LMS Politala".to_string()),
            team_teaching: Some("Arwin Wahyu Saputra, S.Pd., M.Pd.; Liny Mardhiyatirrahmah, M.Pd.; Dewi Indra Anggraeni, M.Pd.".to_string()),
            status: "final",
            extra_json: json!({"source_pdf": "RPS matematika diskrit OBE rev 2025.pdf"}),
        })
        .await?;

        let md_weeks = [
            (
                "1",
                false,
                "Mahasiswa mampu memahami kontrak perkuliahan serta menjelaskan konsep proposisi, operator logika dasar, negasi, dan tabel kebenaran",
                "• Kontrak perkuliahan\n• Pengenalan matematika diskrit dan logika matematika\n• Proposisi dan kalimat terbuka\n• Operator logika dasar (negasi, konjungsi, disjungsi, XOR)\n• Tabel kebenaran\n• Penerapan logika dan negasi di bidang komputer jaringan",
                "• Mahasiswa memahami ruang lingkup dan kontrak perkuliahan\n• Mahasiswa membedakan proposisi dan kalimat terbuka\n• Mahasiswa menyusun tabel kebenaran dari proposisi dengan operator logika dasar",
                "Ketepatan mahasiswa dalam:\n• menjelaskan ruang lingkup pokok bahasan matematika diskrit\n• membedakan proposisi dan kalimat terbuka\n• menentukan nilai kebenaran proposisi dan negasinya",
                "Mahasiswa mampu:\n• memahami konsep proposisi dan kalimat terbuka\n• menyusun tabel kebenaran dari operator logika dasar",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [2], [4]",
            ),
            (
                "2",
                false,
                "Mahasiswa mampu memahami konsep pernyataan majemuk, implikasi, dan ekuivalensi logis serta membedakan tautologi, kontradiksi, dan kontingensi",
                "• Implikasi dan biimplikasi (konvers, invers, kontraposisi)\n• Pernyataan majemuk dan ekuivalensi logika\n• Hukum-hukum logika (asosiatif, komutatif, De Morgan)\n• Penyederhanaan pernyataan majemuk\n• Tautologi, kontradiksi, dan kontingensi",
                "• Mahasiswa menyusun tabel kebenaran pernyataan majemuk\n• Mahasiswa menyederhanakan pernyataan dengan hukum-hukum logika",
                "Ketepatan mahasiswa dalam:\n• menentukan nilai kebenaran implikasi dan biimplikasi\n• membuktikan ekuivalensi logika dengan hukum logika",
                "Mahasiswa mampu:\n• menyederhanakan pernyataan majemuk\n• membedakan tautologi, kontradiksi, dan kontingensi",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [2], [4]",
            ),
            (
                "3",
                false,
                "Mahasiswa mampu menarik kesimpulan dari beberapa premis serta memahami pernyataan berkuantor",
                "• Inferensi logis (modus ponens, modus tollens, silogisme)\n• Validitas argumen dan logika predikat (kuantor universal & eksistensial)\n• Translasi kalimat ke dalam bentuk logika\n• Penerapan logika pada pengambilan keputusan dalam pemrograman dan jaringan komputer",
                "• Mahasiswa menguji validitas argumen menggunakan aturan inferensi\n• Mahasiswa menerapkan logika pada kasus pemrograman sederhana",
                "Ketepatan mahasiswa dalam:\n• menarik kesimpulan dari premis\n• menyatakan kalimat berkuantor secara valid",
                "Mahasiswa mampu:\n• menguji validitas argumen\n• menerapkan logika pengambilan keputusan pada pemrograman & jaringan",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [2], [4]",
            ),
            (
                "4",
                false,
                "Mahasiswa mampu menyajikan himpunan, menggunakan diagram Venn, dan menyelesaikan operasi antar himpunan beserta aplikasinya",
                "• Penyajian himpunan dan diagram Venn\n• Relasi antar himpunan (bagian, sama, saling lepas)\n• Operasi himpunan (gabungan, irisan, selisih, komplemen, beda setangkup)\n• Hukum-hukum himpunan & aplikasi dalam informatika",
                "• Mahasiswa menggambarkan operasi himpunan dengan diagram Venn\n• Mahasiswa menyelesaikan soal cerita informatika dengan operasi himpunan",
                "Ketepatan mahasiswa dalam:\n• menggambarkan diagram Venn\n• menyelesaikan operasi himpunan kompleks",
                "Mahasiswa mampu:\n• menerapkan hukum dan operasi himpunan dalam informatika",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [2], [4]",
            ),
            (
                "5",
                false,
                "Mahasiswa mampu menggunakan kaidah pencacahan dan konsep permutasi untuk menyelesaikan permasalahan pencacahan",
                "• Kaidah penjumlahan & kaidah perkalian\n• Prinsip kombinatorika dasar\n• Permutasi, permutasi dengan elemen sama, dan permutasi siklis",
                "• Mahasiswa menghitung banyaknya cara dengan kaidah penjumlahan/perkalian\n• Mahasiswa menyelesaikan kasus permutasi elemen sama dan siklis",
                "Ketepatan mahasiswa dalam:\n• menyelesaikan soal kaidah pencacahan dan permutasi",
                "Mahasiswa mampu:\n• memecahkan masalah pencacahan permutasi secara tepat",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [2], [4]",
            ),
            (
                "6",
                false,
                "Mahasiswa mampu menyelesaikan permasalahan kombinasi serta permutasi dan kombinasi dengan pengulangan beserta aplikasinya",
                "• Rumus kombinasi & hubungannya dengan permutasi\n• Permutasi dan kombinasi dengan pengulangan (repetisi)\n• Penerapan pada masalah komputer jaringan (jumlah kemungkinan kata sandi atau alamat)",
                "• Mahasiswa membedakan kasus permutasi dan kombinasi\n• Mahasiswa menghitung kombinasi kapasitas kata sandi & pengalamatan jaringan",
                "Ketepatan mahasiswa dalam:\n• membedakan permutasi dan kombinasi dengan/tanpa pengulangan\n• menerapkan kombinasi pada masalah jaringan",
                "Mahasiswa mampu:\n• menyelesaikan perhitungan keamanan password & ruang alamat jaringan",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [2], [4]",
            ),
            (
                "7",
                false,
                "Mahasiswa mampu memahami konsep dasar peluang serta menyelesaikan soal cerita yang berkaitan dengan teori dasar peluang",
                "• Ruang sampel dan kejadian\n• Sifat dasar peluang & peluang kejadian majemuk\n• Aplikasi peluang dalam bidang komputer jaringan",
                "• Mahasiswa menentukan ruang sampel dan peluang kejadian majemuk\n• Mahasiswa menganalisis probabilitas kegagalan/trafik jaringan",
                "Ketepatan mahasiswa dalam:\n• menghitung peluang kejadian sederhana & majemuk",
                "Mahasiswa mampu:\n• menerapkan peluang diskrit pada kasus komputer jaringan",
                2.84,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [2], [4]",
            ),
            (
                "8",
                true,
                "UTS (mencakup materi pertemuan 1 – 7)",
                "Evaluasi Logika Matematika, Himpunan, Kombinatorial, dan Peluang Diskrit",
                "• Mahasiswa mengerjakan soal UTS tertulis secara mandiri",
                "Skor rata-rata sumatif minimal 50",
                "Ketuntasan capaian Sub-CPMK055-1 s.d. Sub-CPMK055-4",
                30.0,
                "30 %",
                "[1], [2], [4]",
            ),
            (
                "9",
                false,
                "Mahasiswa mampu memahami konsep relasi, sifat relasi, serta fungsi beserta jenis-jenisnya",
                "• Definisi relasi dan representasi matriks/graf\n• Sifat relasi (refleksif, simetris, transitif, ekuivalensi)\n• Konsep fungsi, domain, kodomain, range\n• Jenis fungsi (injektif, surjektif, bijektif)",
                "• Mahasiswa menentukan sifat relasi dan jenis fungsi\n• Mahasiswa memodelkan pemetaan hash/relasi tabel basis data",
                "Ketepatan mahasiswa dalam:\n• mengidentifikasi sifat relasi dan klasifikasi fungsi",
                "Mahasiswa mampu:\n• merepresentasikan relasi dan fungsi diskrit",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [2], [4]",
            ),
            (
                "10",
                false,
                "Mahasiswa mampu menentukan komposisi fungsi dan invers fungsi serta menerapkannya",
                "• Komposisi fungsi\n• Invers fungsi dan syarat eksistensi\n• Penerapan fungsi bijektif dan invers pada kriptografi sederhana",
                "• Mahasiswa menghitung komposisi & invers fungsi\n• Mahasiswa menyimulasikan enkripsi-dekripsi fungsi invers sederhana",
                "Ketepatan mahasiswa dalam:\n• menyelesaikan komposisi dan invers fungsi",
                "Mahasiswa mampu:\n• menerapkan konsep fungsi invers pada sistem komputasi",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [2]",
            ),
            (
                "11",
                false,
                "Mahasiswa mampu membuktikan dan menyederhanakan ekspresi aljabar Boolean",
                "• Aksioma dan hukum aljabar Boolean\n• Dualitas dan prinsip penyederhanaan ekspresi Boolean\n• Penerapan penyederhanaan logika digital",
                "• Mahasiswa membuktikan kesamaan ekspresi dengan hukum Boolean\n• Mahasiswa menyederhanakan persamaan logika digital",
                "Ketepatan mahasiswa dalam:\n• membuktikan dan menyederhanakan ekspresi Boolean",
                "Mahasiswa mampu:\n• meminimalkan kompleksitas ekspresi Boolean",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [2]",
            ),
            (
                "12",
                false,
                "Mahasiswa mampu menyusun fungsi Boolean dalam bentuk kanonik dan merancang rangkaian gerbang logika",
                "• Fungsi Boolean, tabel kebenaran, dan bentuk kanonik (SOP/POS)\n• Penyederhanaan Peta Karnaugh\n• Rangkaian gerbang logika (AND, OR, NOT, NAND, NOR, XOR)",
                "• Mahasiswa mengonversi tabel kebenaran ke bentuk kanonik SOP/POS\n• Mahasiswa merancang rangkaian gerbang logika digital",
                "Ketepatan mahasiswa dalam:\n• menyusun bentuk kanonik & merancang gerbang logika",
                "Mahasiswa mampu:\n• mengimplementasikan fungsi Boolean ke gerbang logika",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [2]",
            ),
            (
                "13",
                false,
                "Mahasiswa mampu menjelaskan konsep dasar teori graf, terminologi, dan representasinya",
                "• Pengertian graf, simpul (vertex), sisi (edge), derajat simpul\n• Representasi graf (matriks ketetanggaan & daftar ketetanggaan)\n• Jalan (walk), lintasan (path), dan siklus (cycle)",
                "• Mahasiswa merepresentasikan permasalahan jaringan dalam graf\n• Mahasiswa menentukan derajat simpul dan lintasan terhubung",
                "Ketepatan mahasiswa dalam:\n• menyusun matriks ketetanggaan dan terminologi graf",
                "Mahasiswa mampu:\n• memodelkan struktur hubungan ke dalam representasi graf",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [2], [3]",
            ),
            (
                "14",
                false,
                "Mahasiswa mampu mengklasifikasikan subgraf dan graf khusus serta menerapkannya pada topologi jaringan",
                "• Subgraf dan komplemen graf\n• Graf khusus (lengkap, bipartit, reguler, planar, graf berbobot)\n• Penerapan teori graf pada desain topologi jaringan komputer (star, ring, mesh)",
                "• Mahasiswa membedakan graf khusus dan topologi jaringan\n• Mahasiswa menganalisis keandalan lintasan pada topologi mesh/ring",
                "Ketepatan mahasiswa dalam:\n• mengidentifikasi graf khusus dan pemodelan topologi jaringan",
                "Mahasiswa mampu:\n• menerapkan teori graf pada perancangan topologi jaringan komputer",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [2], [3]",
            ),
            (
                "15",
                false,
                "Mahasiswa mampu menjelaskan konsep pohon, pohon merentang, serta menerapkan algoritma Prim dan Kruskal",
                "• Definisi pohon (tree) dan sifat-sifatnya\n• Pohon merentang (spanning tree) & minimum spanning tree (MST)\n• Algoritma Prim dan Algoritma Kruskal untuk optimasi rute jaringan kabel",
                "• Mahasiswa menentukan MST graf berbobot dengan algoritma Prim dan Kruskal\n• Mahasiswa mengoptimasi panjang kabel antar gedung kampus dengan MST",
                "Ketepatan mahasiswa dalam:\n• mengeksekusi langkah algoritma Prim & Kruskal serta bobot minimumnya",
                "Mahasiswa mampu:\n• mengoptimasi jaringan kabel/routing menggunakan MST Prim & Kruskal",
                2.84,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [2], [3]",
            ),
            (
                "16",
                true,
                "UAS (mencakup materi pertemuan 9 – 15)",
                "Evaluasi Relasi & Fungsi, Aljabar Boolean, Teori Graf, dan Teori Pohon (Prim & Kruskal)",
                "• Mahasiswa mengerjakan soal UAS tertulis secara mandiri",
                "Skor rata-rata sumatif minimal 50",
                "Ketuntasan capaian Sub-CPMK055-5 s.d. Sub-CPMK055-8",
                30.0,
                "30 %",
                "[1], [2], [3]",
            ),
        ];

        for (idx, (mg, is_ujian, sub, bk, peng, krit, ind, bobot, blabel, refs)) in md_weeks.iter().enumerate() {
            create!(RpsMinggu {
                rps_document_id: rps_md.id,
                sub_cpmk_id: None::<i64>,
                cpmk_id: cpmk_md,
                minggu_ke: (*mg).to_string(),
                urutan: (idx + 1) as i32,
                is_ujian: *is_ujian,
                kemampuan_akhir: (*sub).to_string(),
                bahan_kajian: Some((*bk).to_string()),
                bentuk_pembelajaran: Some(if *is_ujian { "Evaluasi" } else { "Kuliah, Praktikum" }.to_string()),
                metode_pembelajaran: Some("Ceramah dan Pembelajaran Kolaboratif".to_string()),
                modalitas: Some("-Auditori dan Visual secara daring\n-Kinestetik secara luring".to_string()),
                alokasi_waktu: Some("1x2x50 menit".to_string()),
                pengalaman_belajar: Some((*peng).to_string()),
                kriteria_penilaian: Some((*krit).to_string()),
                indikator_penilaian: Some((*ind).to_string()),
                bobot_mingguan_json: json!({"bobot": bobot, "label": blabel}),
                bobot_persen: *bobot,
                referensi: Some((*refs).to_string()),
            })
            .await?;
        }

        for (idx, (kat, bentuk, komp, bobot, ket)) in [
            (
                "Kuliah, Praktikum",
                "Formatif",
                "Sikap (Kehadiran dan Keaktifan)",
                20.0,
                "-",
            ),
            (
                "Kuliah, Praktikum",
                "Sumatif",
                "Tugas",
                20.0,
                "Rata-rata skor sumatif minimal 50",
            ),
            (
                "Kuliah, Praktikum",
                "Sumatif",
                "UTS",
                30.0,
                "Rata-rata skor sumatif minimal 50",
            ),
            (
                "Kuliah, Praktikum",
                "Sumatif",
                "UAS",
                30.0,
                "Rata-rata skor sumatif minimal 50",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            create!(RpsPenilaian {
                rps_document_id: rps_md.id,
                cpmk_id: cpmk_md,
                kategori: kat,
                bentuk_penilaian: bentuk,
                komponen: komp,
                bobot_persen: bobot,
                tahap_penilaian: Some("Perkuliahan, Tengah Semester, Akhir Semester".to_string()),
                teknik_penilaian: Some(bentuk.to_string()),
                instrumen: Some("Rubrik & Tes Tertulis".to_string()),
                kriteria: Some(ket.to_string()),
                keterangan: Some(ket.to_string()),
                urutan: (idx + 1) as i32,
            })
            .await?;
        }

        for (tipe, judul, teknik, items) in [
            (
                "sikap",
                "Penilaian Sikap (Kehadiran 50% & Keaktifan 50%)",
                "Observasi dan Partisipasi",
                json!([
                    {"Deskripsi Keaktifan": "Tenang, memperhatikan, solutif, aktif berdiskusi dan bekerjasama", "Skor": "90 – 100"},
                    {"Deskripsi Keaktifan": "Tenang, memperhatikan, bertanya", "Skor": "80 – 89"},
                    {"Deskripsi Keaktifan": "Tenang, memperhatikan", "Skor": "70 – 79"},
                    {"Deskripsi Keaktifan": "Tenang namun tidak memperhatikan", "Skor": "60 – 69"},
                    {"Deskripsi Keaktifan": "Tidak tenang dan tidak memperhatikan", "Skor": "0 – 59"}
                ]),
            ),
            (
                "tugas",
                "Penilaian Tugas (Matematika Diskrit)",
                "Tes tertulis",
                json!([
                    {"No Soal": "1", "Kisi-kisi Soal": "Soal tabel kebenaran, penyederhanaan pernyataan majemuk, dan validitas argumen", "Pokok Bahasan": "Logika Matematika", "Sub-CPMK": "Sub-CPMK055-1", "Panduan Skoring": "Langkah penyelesaian benar bernilai 60% skor; Hasil akhir benar bernilai 40% skor", "Skor": 15},
                    {"No Soal": "2", "Kisi-kisi Soal": "Soal operasi himpunan, diagram Venn, dan soal cerita himpunan", "Pokok Bahasan": "Himpunan", "Sub-CPMK": "Sub-CPMK055-2", "Panduan Skoring": "Langkah penyelesaian benar bernilai 60% skor; Hasil akhir benar bernilai 40% skor", "Skor": 10},
                    {"No Soal": "3", "Kisi-kisi Soal": "Soal kaidah pencacahan, permutasi, dan kombinasi", "Pokok Bahasan": "Kombinatorial", "Sub-CPMK": "Sub-CPMK055-3", "Panduan Skoring": "Pemilihan rumus tepat 40%; Perhitungan dan hasil akhir benar 60%", "Skor": 15},
                    {"No Soal": "4", "Kisi-kisi Soal": "Soal cerita peluang kejadian sederhana dan majemuk", "Pokok Bahasan": "Peluang", "Sub-CPMK": "Sub-CPMK055-4", "Panduan Skoring": "Ruang sampel & kejadian benar 40%; Perhitungan benar 60%", "Skor": 10},
                    {"No Soal": "5", "Kisi-kisi Soal": "Soal domain, kodomain, range, jenis fungsi, komposisi, dan invers fungsi", "Pokok Bahasan": "Relasi dan Fungsi", "Sub-CPMK": "Sub-CPMK055-5", "Panduan Skoring": "Langkah penyelesaian benar 60%; Hasil akhir benar 40%", "Skor": 10},
                    {"No Soal": "6", "Kisi-kisi Soal": "Soal pembuktian hukum aljabar Boolean, penyederhanaan fungsi, dan gerbang logika", "Pokok Bahasan": "Aljabar dan Fungsi Boolean", "Sub-CPMK": "Sub-CPMK055-6", "Panduan Skoring": "Penyederhanaan benar 60%; Rangkaian gerbang logika benar 40%", "Skor": 15},
                    {"No Soal": "7", "Kisi-kisi Soal": "Soal representasi graf, terminologi, jalan, lintasan, siklus, subgraf, dan graf khusus", "Pokok Bahasan": "Teori Graf", "Sub-CPMK": "Sub-CPMK055-7", "Panduan Skoring": "Representasi graf benar 50%; Analisis dan hasil akhir benar 50%", "Skor": 15},
                    {"No Soal": "8", "Kisi-kisi Soal": "Soal pohon merentang menggunakan algoritma Prim dan Kruskal pada graf berbobot", "Pokok Bahasan": "Teori Pohon", "Sub-CPMK": "Sub-CPMK055-8", "Panduan Skoring": "Langkah algoritma benar 60%; Bobot pohon merentang benar 40%", "Skor": 10}
                ]),
            ),
            (
                "uts",
                "Penilaian UTS (Matematika Diskrit)",
                "Tes tertulis",
                json!([
                    {"No Soal": "1", "Kisi-kisi Soal": "Tabel kebenaran, ekuivalensi, penyederhanaan pernyataan majemuk, tautologi, kontradiksi, kontingensi", "Pokok Bahasan": "Logika Matematika", "Sub-CPMK": "Sub-CPMK055-1", "Panduan Skoring": "Setiap langkah penyelesaian benar bernilai 3 poin", "Skor": 15},
                    {"No Soal": "2", "Kisi-kisi Soal": "Validitas argumen (inferensi) dan pernyataan berkuantor", "Pokok Bahasan": "Logika Matematika", "Sub-CPMK": "Sub-CPMK055-1", "Panduan Skoring": "Penarikan kesimpulan benar 10 poin; Kesimpulan akhir 5 poin", "Skor": 15},
                    {"No Soal": "3", "Kisi-kisi Soal": "Operasi himpunan, diagram Venn, dan soal cerita himpunan", "Pokok Bahasan": "Himpunan", "Sub-CPMK": "Sub-CPMK055-2", "Panduan Skoring": "Jawaban benar bernilai 15 poin", "Skor": 15},
                    {"No Soal": "4", "Kisi-kisi Soal": "Kaidah penjumlahan, kaidah perkalian, dan permutasi", "Pokok Bahasan": "Kaidah Pencacahan dan Permutasi", "Sub-CPMK": "Sub-CPMK055-3", "Panduan Skoring": "Jawaban benar bernilai 15 poin", "Skor": 15},
                    {"No Soal": "5", "Kisi-kisi Soal": "Kombinasi serta permutasi dan kombinasi dengan pengulangan", "Pokok Bahasan": "Kombinasi", "Sub-CPMK": "Sub-CPMK055-3", "Panduan Skoring": "Jawaban benar bernilai 15 poin", "Skor": 15},
                    {"No Soal": "6", "Kisi-kisi Soal": "Peluang kejadian sederhana dan majemuk dalam bentuk soal cerita", "Pokok Bahasan": "Peluang", "Sub-CPMK": "Sub-CPMK055-4", "Panduan Skoring": "Ruang sampel benar 10 poin; Perhitungan peluang benar 15 poin", "Skor": 25}
                ]),
            ),
            (
                "uas",
                "Penilaian UAS (Matematika Diskrit)",
                "Tes tertulis",
                json!([
                    {"No Soal": "1", "Kisi-kisi Soal": "Domain, kodomain, range, dan jenis fungsi (injektif, surjektif, bijektif)", "Pokok Bahasan": "Relasi dan Fungsi", "Sub-CPMK": "Sub-CPMK055-5", "Panduan Skoring": "Jawaban benar bernilai 15 poin", "Skor": 15},
                    {"No Soal": "2", "Kisi-kisi Soal": "Komposisi fungsi dan fungsi invers", "Pokok Bahasan": "Komposisi dan Invers Fungsi", "Sub-CPMK": "Sub-CPMK055-5", "Panduan Skoring": "Jawaban benar bernilai 15 poin", "Skor": 15},
                    {"No Soal": "3", "Kisi-kisi Soal": "Pembuktian dan penyederhanaan ekspresi menggunakan hukum aljabar Boolean", "Pokok Bahasan": "Aljabar Boolean", "Sub-CPMK": "Sub-CPMK055-6", "Panduan Skoring": "Jawaban benar bernilai 15 poin", "Skor": 15},
                    {"No Soal": "4", "Kisi-kisi Soal": "Fungsi Boolean: tabel kebenaran, bentuk kanonik, penyederhanaan, dan gerbang logika", "Pokok Bahasan": "Fungsi Boolean", "Sub-CPMK": "Sub-CPMK055-6", "Panduan Skoring": "Penyederhanaan benar 10 poin; Gerbang logika benar 5 poin", "Skor": 15},
                    {"No Soal": "5", "Kisi-kisi Soal": "Representasi graf, terminologi, jalan, lintasan, siklus, subgraf, dan graf khusus", "Pokok Bahasan": "Teori Graf", "Sub-CPMK": "Sub-CPMK055-7", "Panduan Skoring": "Representasi graf benar 10 poin; Analisis benar 10 poin", "Skor": 20},
                    {"No Soal": "6", "Kisi-kisi Soal": "Pohon merentang minimum menggunakan algoritma Prim dan Kruskal", "Pokok Bahasan": "Teori Pohon", "Sub-CPMK": "Sub-CPMK055-8", "Panduan Skoring": "Langkah algoritma benar 12 poin; Bobot pohon merentang benar 8 poin", "Skor": 20}
                ]),
            ),
        ] {
            create!(RpsRubrik {
                rps_document_id: rps_md.id,
                tipe,
                judul,
                teknik_penilaian: Some(teknik.to_string()),
                items_json: items,
            })
            .await?;
        }
    }

    // 4. Etika Profesi (EII245202) — referensi rps etika profesi revisi OBE 2026.pdf
    if let Some(&ep_id) = mk_ids.get("EII245202")
        && RpsDocument::query()
            .filter(RpsDocument::mata_kuliah_id.eq(ep_id))
            .first()
            .await?
            .is_none()
    {
        let cpmk_ep = cpmk_ids.get("CPMK042").copied();
        let rps_ep = create!(RpsDocument {
            mata_kuliah_id: ep_id,
            rps_template_id: tpl_baru_id,
            penyusun_id: dosen_id,
            tahun_ajaran: "2025/2026",
            semester_label: "Genap",
            revisi_ke: "01",
            tanggal_pengesahan: Some("2026".to_string()),
            penyusun_rps: Some("Arwin Wahyu Saputra, S.Pd., M.Pd.; Dewi Indra Anggraeni, M.Pd.".to_string()),
            tahun_cover: Some("2026".to_string()),
            koordinator_mk: Some("Arwin Wahyu Saputra, S.Pd., M.Pd.".to_string()),
            dosen_pengampu: Some("Arwin Wahyu Saputra, S.Pd., M.Pd.; Dewi Indra Anggraeni, M.Pd.".to_string()),
            koordinator_prodi: Some("Eka Wahyu Sholeha, M.Kom.".to_string()),
            deskripsi_mk: Some("Mata kuliah Etika Profesi membekali mahasiswa pemahaman teori tanggung jawab profesional di bidang teknologi informasi, meliputi konsep etika, filsafat, moral dan norma, sejarah etika komputer, pekerjaan, profesi dan profesionalisme, kode etik dan organisasi profesi TI, cyber crime, cyber ethics dan netiket, serta pengetahuan tentang HAKI, UU Telekomunikasi, dan UU ITE.".to_string()),
            tujuan_mk: Some("Membekali mahasiswa kemampuan memahami dan menerapkan konsep dasar etika profesi untuk memecahkan permasalahan sehari-hari di bidang teknologi informasi, baik secara mandiri maupun melalui kerja sama tim.".to_string()),
            pustaka_utama: Some("[1]. Isnanto, R. R. (2009). Buku Ajar Etika Profesi. Undip.\n[2]. Bertens, K. (2013). Etika. Jakarta: Gramedia.\n[3]. Velasquez, M. G. (2011). Business Ethics: Concepts and Cases. Pearson.\n[4]. Quinn, M. J. (2020). Ethics for the Information Age. Pearson.".to_string()),
            pustaka_pendukung: Some("[5]. Gotterbarn, D., et al. ACM Code of Ethics and Professional Conduct.\n[6]. IEEE Code of Ethics.\n[7]. Undang-Undang Nomor 11 Tahun 2008 tentang Informasi dan Transaksi Elektronik.".to_string()),
            media_pembelajaran: Some("Studi Kasus Hukum Siber, LMS Politala, Proyektor, Bahan Ajar Etika Profesi".to_string()),
            team_teaching: Some("Arwin Wahyu Saputra, S.Pd., M.Pd.; Dewi Indra Anggraeni, M.Pd.".to_string()),
            status: "final",
            extra_json: json!({"source_pdf": "rps etika profesi revisi OBE 2026.pdf"}),
        })
        .await?;

        let ep_weeks = [
            (
                "1",
                false,
                "Mahasiswa mampu memahami ruang lingkup pokok bahasan dan kontrak perkuliahan serta konsep etika, profesi, filsafat, moral, dan norma dalam lingkungan sosial dan pribadi",
                "• Ruang lingkup pokok bahasan dan kontrak perkuliahan\n• Indikator penilaian akhir dalam pembelajaran\n• Pengertian etika dan pengertian profesi\n• Ciri khas profesi\n• Latar belakang dan konsep etika, filsafat, moral, dan norma dalam lingkungan sosial dan pribadi",
                "• Mahasiswa memahami ruang lingkup dan kontrak perkuliahan\n• Mahasiswa membedakan etika, filsafat, moral, dan norma melalui contoh kasus",
                "Ketepatan mahasiswa dalam:\n• menjelaskan ruang lingkup Etika Profesi\n• menjelaskan ciri khas profesi dan membedakan etika, filsafat, moral, dan norma",
                "Mahasiswa mampu:\n• memahami kontrak perkuliahan dan konsep dasar etika & profesi",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [2]",
            ),
            (
                "2",
                false,
                "Mahasiswa mampu memahami dan menjelaskan pengertian, persamaan, dan perbedaan profesi dan profesionalisme dalam dunia kerja",
                "• Pengertian profesi dan profesionalisme\n• Persamaan dan perbedaan profesi dan profesionalisme\n• Profesionalisme dalam dunia kerja\n• Studi kasus: sikap profesional seorang praktisi TI",
                "• Mahasiswa membandingkan profesi dan profesionalisme\n• Mahasiswa menganalisis sikap profesional pada studi kasus dunia kerja",
                "Ketepatan mahasiswa dalam:\n• menentukan persamaan & perbedaan profesi dan profesionalisme\n• menganalisis studi kasus",
                "Mahasiswa mampu:\n• menjelaskan penerapan profesionalisme praktisi TI di dunia kerja",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [2], [3]",
            ),
            (
                "3",
                false,
                "Mahasiswa mampu memahami dan menjelaskan sejarah dan perkembangan etika komputer dalam penerapan generasi 4.0 dan society 5.0",
                "• Sejarah etika komputer\n• Perkembangan etika komputer\n• Etika komputer pada era generasi 4.0 dan society 5.0\n• Studi kasus: isu etika pada penggunaan teknologi digital",
                "• Mahasiswa menelusuri sejarah etika komputer\n• Mahasiswa mendiskusikan isu etika teknologi digital era 4.0 & society 5.0",
                "Ketepatan mahasiswa dalam:\n• menjelaskan perkembangan etika komputer era 4.0 & 5.0",
                "Mahasiswa mampu:\n• mengidentifikasi isu etika penggunaan teknologi digital",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [4]",
            ),
            (
                "4",
                false,
                "Mahasiswa mampu memahami jenis-jenis ancaman (threats) melalui TI serta kasus-kasus computer crime / cyber crime",
                "• Jenis-jenis ancaman (threats) melalui TI\n• Computer crime dan cyber crime\n• Kasus-kasus computer crime/cyber crime\n• Cyber ethics dan netiket dalam penggunaan internet",
                "• Mahasiswa mengidentifikasi ancaman melalui TI\n• Mahasiswa menganalisis kasus cyber crime dan netiket internet",
                "Ketepatan mahasiswa dalam:\n• mengidentifikasi ancaman TI dan kasus cyber crime\n• menerapkan cyber ethics",
                "Mahasiswa mampu:\n• menjelaskan jenis ancaman TI dan netiket berinternet",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [4]",
            ),
            (
                "5",
                false,
                "Mahasiswa mampu memahami dan menjelaskan IT audit trail, real time audit, dan IT forensics",
                "• IT audit trail\n• Real time audit\n• IT forensics\n• Studi kasus: penelusuran jejak kejadian pada sistem informasi",
                "• Mahasiswa menjelaskan konsep IT audit trail, real time audit, dan IT forensics\n• Mahasiswa menelaah studi kasus penelusuran jejak kejadian",
                "Ketepatan mahasiswa dalam:\n• menjelaskan IT audit trail, real time audit, dan IT forensics",
                "Mahasiswa mampu:\n• menjelaskan peran audit dan forensik dalam penanganan cyber crime",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [4]",
            ),
            (
                "6",
                false,
                "Mahasiswa mampu membandingkan cyber law, Computer Crime Act, dan Council of Europe Convention on Cybercrime",
                "• Cyber law\n• Computer Crime Act\n• Council of Europe Convention on Cybercrime\n• Tabel perbandingan ketiga regulasi siber",
                "• Mahasiswa membandingkan cyber law, Computer Crime Act, dan Convention on Cybercrime dalam bentuk tabel",
                "Ketepatan mahasiswa dalam:\n• membandingkan cakupan regulasi hukum siber",
                "Mahasiswa mampu:\n• menentukan persamaan & perbedaan regulasi cyber crime",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [4], [7]",
            ),
            (
                "7",
                false,
                "Mahasiswa mampu memahami dan menjelaskan UU Hak Cipta serta prosedur pendaftaran HAKI",
                "• Ketentuan umum dan lingkup hak cipta\n• Perlindungan dan pembatasan hak cipta\n• Prosedur pendaftaran HAKI perangkat lunak & karya TI",
                "• Mahasiswa menentukan perlindungan & pembatasan hak cipta pada contoh kasus\n• Mahasiswa menjelaskan alur pendaftaran HAKI",
                "Ketepatan mahasiswa dalam:\n• menjelaskan hak cipta dan prosedur pendaftaran HAKI",
                "Mahasiswa mampu:\n• mengaplikasikan aturan perlindungan HAKI pada karya TI",
                2.84,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1]",
            ),
            (
                "8",
                true,
                "UTS (mencakup materi pertemuan 1 – 7)",
                "Evaluasi Etika, Profesionalisme, Cyber Crime, IT Forensics, Cyber Law, dan HAKI",
                "• Mahasiswa mengerjakan soal UTS tertulis",
                "Skor rata-rata sumatif minimal 50",
                "Ketuntasan Sub-CPMK-1.1 s.d. Sub-CPMK-1.5",
                30.0,
                "30 %",
                "[1], [4]",
            ),
            (
                "9",
                false,
                "Mahasiswa mampu memahami dan menjelaskan UU Telekomunikasi",
                "• UU Telekomunikasi\n• Asas dan tujuan telekomunikasi\n• Penyelenggaraan telekomunikasi\n• Penyidikan, sanksi administrasi, dan ketentuan pidana",
                "• Mahasiswa menelaah penyelenggaraan, penyidikan, dan sanksi dalam UU Telekomunikasi",
                "Ketepatan mahasiswa dalam:\n• menjelaskan asas, penyelenggaraan, dan sanksi telekomunikasi",
                "Mahasiswa mampu:\n• memahami kerangka hukum penyelenggaraan telekomunikasi",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1]",
            ),
            (
                "10",
                false,
                "Mahasiswa mampu memahami dan menjelaskan UU Informasi dan Transaksi Elektronik (ITE) beserta peraturan terkait",
                "• UU Informasi dan Transaksi Elektronik (ITE)\n• Peraturan lain terkait (Peraturan BI tentang internet banking)\n• Studi kasus: pelanggaran UU ITE",
                "• Mahasiswa menelaah pokok UU ITE & internet banking\n• Mahasiswa menganalisis studi kasus pelanggaran UU ITE",
                "Ketepatan mahasiswa dalam:\n• menerapkan ketentuan UU ITE pada studi kasus",
                "Mahasiswa mampu:\n• menganalisis kasus hukum transaksi elektronik berdasarkan UU ITE",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [7]",
            ),
            (
                "11",
                false,
                "Mahasiswa mampu memahami prosedur pendirian bisnis, kontrak kerja, prosedur pengadaan, kontrak bisnis, dan pakta integritas",
                "• Prosedur pendirian bisnis TI\n• Kontrak kerja & kontrak bisnis\n• Prosedur pengadaan\n• Pakta integritas",
                "• Mahasiswa menelaah contoh kontrak kerja, kontrak bisnis, dan pakta integritas",
                "Ketepatan mahasiswa dalam:\n• menjelaskan prosedur pendirian bisnis, kontrak kerja, dan pengadaan",
                "Mahasiswa mampu:\n• menelaah klausul kontrak kerja, pengadaan, dan pakta integritas",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [3]",
            ),
            (
                "12",
                false,
                "Mahasiswa mampu memahami jenis-jenis profesi di bidang TI beserta standar profesinya",
                "• Jenis-jenis profesi di bidang TI & deskripsi kerjanya\n• Standar profesi ACM dan IEEE\n• Standar profesi di Indonesia dan regional",
                "• Mahasiswa mengidentifikasi profesi TI & deskripsi kerjanya\n• Mahasiswa menelaah kode etik ACM dan IEEE",
                "Ketepatan mahasiswa dalam:\n• menjelaskan standar profesi ACM, IEEE, dan Indonesia",
                "Mahasiswa mampu:\n• memetakan jenis profesi TI dan kode etiknya",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [5], [6]",
            ),
            (
                "13",
                false,
                "Mahasiswa mampu memahami model dan standar profesi di berbagai negara",
                "• Model dan standar profesi di USA dan Kanada\n• Model dan standar profesi di Eropa (Inggris, Jerman, Perancis)\n• Perbandingan dengan model dan standar profesi di Indonesia",
                "• Mahasiswa membandingkan standar profesi TI lintas negara dengan Indonesia",
                "Ketepatan mahasiswa dalam:\n• membandingkan model standar profesi global dengan Indonesia",
                "Mahasiswa mampu:\n• menentukan perbedaan model profesi TI internasional dan nasional",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1]",
            ),
            (
                "14",
                false,
                "Mahasiswa mampu memahami contoh-contoh sertifikasi profesi nasional dan internasional",
                "• Contoh sertifikasi nasional (BNSP) dan internasional\n• Sertifikasi software & database development\n• Sertifikasi administration, maintenance, management, dan audit TI",
                "• Mahasiswa mengelompokkan sertifikasi berdasarkan bidang kerja TI\n• Mahasiswa memilih sertifikasi sesuai rencana karier",
                "Ketepatan mahasiswa dalam:\n• mengelompokkan sertifikasi sesuai bidang kerja TI",
                "Mahasiswa mampu:\n• menentukan peta sertifikasi kompetensi TI untuk rencana karier",
                2.86,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1]",
            ),
            (
                "15",
                false,
                "Mahasiswa mampu menjelaskan prinsip integrity, confidentiality, dan availability (CIA) dalam keamanan informasi",
                "• Integrity\n• Confidentiality\n• Availability\n• Studi kasus: pelanggaran integrity, confidentiality, atau availability pada sistem informasi",
                "• Mahasiswa menganalisis studi kasus pelanggaran CIA pada sistem informasi",
                "Ketepatan mahasiswa dalam:\n• menganalisis kasus pelanggaran integrity, confidentiality, dan availability",
                "Mahasiswa mampu:\n• menerapkan prinsip CIA dalam audit kasus keamanan informasi",
                2.84,
                "• Sikap 10 %\n• Tugas 10 %",
                "[1], [4]",
            ),
            (
                "16",
                true,
                "UAS (mencakup materi pertemuan 9 – 15)",
                "Evaluasi UU Telekomunikasi, UU ITE, Kontrak Bisnis, Standar Profesi, Sertifikasi, dan CIA",
                "• Mahasiswa mengerjakan soal UAS tertulis",
                "Skor rata-rata sumatif minimal 50",
                "Ketuntasan Sub-CPMK-1.6 s.d. Sub-CPMK-1.9",
                30.0,
                "30 %",
                "[1], [4]",
            ),
        ];

        for (idx, (mg, is_ujian, sub, bk, peng, krit, ind, bobot, blabel, refs)) in ep_weeks.iter().enumerate() {
            create!(RpsMinggu {
                rps_document_id: rps_ep.id,
                sub_cpmk_id: None::<i64>,
                cpmk_id: cpmk_ep,
                minggu_ke: (*mg).to_string(),
                urutan: (idx + 1) as i32,
                is_ujian: *is_ujian,
                kemampuan_akhir: (*sub).to_string(),
                bahan_kajian: Some((*bk).to_string()),
                bentuk_pembelajaran: Some(if *is_ujian { "Evaluasi" } else { "Kuliah" }.to_string()),
                metode_pembelajaran: Some("Diskusi Kelompok, Case Study, Problem Based Learning".to_string()),
                modalitas: Some("-Auditori dan Visual secara daring\n-Kinestetik secara luring".to_string()),
                alokasi_waktu: Some("2x2x50 menit".to_string()),
                pengalaman_belajar: Some((*peng).to_string()),
                kriteria_penilaian: Some((*krit).to_string()),
                indikator_penilaian: Some((*ind).to_string()),
                bobot_mingguan_json: json!({"bobot": bobot, "label": blabel}),
                bobot_persen: *bobot,
                referensi: Some((*refs).to_string()),
            })
            .await?;
        }

        for (idx, (kat, bentuk, komp, bobot, ket)) in [
            ("Kuliah", "Formatif", "Sikap (Kehadiran dan Keaktifan)", 20.0, "-"),
            ("Kuliah", "Sumatif", "Tugas", 20.0, "Rata-rata skor sumatif minimal 50"),
            ("Kuliah", "Sumatif", "UTS", 30.0, "Rata-rata skor sumatif minimal 50"),
            ("Kuliah", "Sumatif", "UAS", 30.0, "Rata-rata skor sumatif minimal 50"),
        ]
        .into_iter()
        .enumerate()
        {
            create!(RpsPenilaian {
                rps_document_id: rps_ep.id,
                cpmk_id: cpmk_ep,
                kategori: kat,
                bentuk_penilaian: bentuk,
                komponen: komp,
                bobot_persen: bobot,
                tahap_penilaian: Some("Perkuliahan, Tengah Semester, Akhir Semester".to_string()),
                teknik_penilaian: Some(bentuk.to_string()),
                instrumen: Some("Rubrik & Tes Tertulis".to_string()),
                kriteria: Some(ket.to_string()),
                keterangan: Some(ket.to_string()),
                urutan: (idx + 1) as i32,
            })
            .await?;
        }

        for (tipe, judul, teknik, items) in [
            (
                "sikap",
                "Penilaian Sikap (Kehadiran 50% & Keaktifan 50%)",
                "Observasi dan Partisipasi",
                json!([
                    {"Deskripsi Keaktifan": "Tenang, memperhatikan, solutif, aktif berdiskusi dan bekerjasama", "Skor": "90 – 100"},
                    {"Deskripsi Keaktifan": "Tenang, memperhatikan, bertanya", "Skor": "80 – 89"},
                    {"Deskripsi Keaktifan": "Tenang, memperhatikan", "Skor": "70 – 79"},
                    {"Deskripsi Keaktifan": "Tenang namun tidak memperhatikan", "Skor": "60 – 69"},
                    {"Deskripsi Keaktifan": "Tidak tenang dan tidak memperhatikan", "Skor": "0 – 59"}
                ]),
            ),
            (
                "tugas",
                "Penilaian Tugas (Etika Profesi)",
                "Tes tertulis",
                json!([
                    {"No Soal": "1", "Kisi-kisi Soal": "Analisis perbedaan etika, moral, norma, profesi, dan profesionalisme pada kasus nyata", "Pokok Bahasan": "Konsep Etika, Profesi, dan Profesionalisme", "Sub-CPMK": "Sub-CPMK-1.1", "Panduan Skoring": "Identifikasi konsep benar 50%; Analisis dan argumentasi benar 50%", "Skor": 15},
                    {"No Soal": "2", "Kisi-kisi Soal": "Telaah perkembangan etika komputer pada era 4.0 dan society 5.0", "Pokok Bahasan": "Sejarah dan Perkembangan Etika Komputer", "Sub-CPMK": "Sub-CPMK-1.2", "Panduan Skoring": "Uraian sejarah benar 50%; Kaitan era 4.0/5.0 benar 50%", "Skor": 15},
                    {"No Soal": "3", "Kisi-kisi Soal": "Studi kasus cyber crime: klasifikasi ancaman, audit trail, dan IT forensics", "Pokok Bahasan": "Ancaman TI, Audit, dan Forensik", "Sub-CPMK": "Sub-CPMK-1.3", "Panduan Skoring": "Klasifikasi ancaman benar 50%; Penjelasan audit trail/forensik benar 50%", "Skor": 20},
                    {"No Soal": "4", "Kisi-kisi Soal": "Tabel perbandingan cyber law dan analisis kasus pelanggaran hak cipta", "Pokok Bahasan": "Cyber Law dan Hak Cipta", "Sub-CPMK": "Sub-CPMK-1.4 dan 1.5", "Panduan Skoring": "Perbandingan/ketentuan benar 60%; Kesimpulan benar 40%", "Skor": 20},
                    {"No Soal": "5", "Kisi-kisi Soal": "Analisis kasus berdasarkan UU Telekomunikasi dan UU ITE", "Pokok Bahasan": "UU Telekomunikasi dan UU ITE", "Sub-CPMK": "Sub-CPMK-1.6", "Panduan Skoring": "Ketentuan relevan benar 60%; Kesimpulan benar 40%", "Skor": 15},
                    {"No Soal": "6", "Kisi-kisi Soal": "Telaah contoh kontrak kerja/pakta integritas dan pemetaan sertifikasi profesi TI", "Pokok Bahasan": "Kontrak Kerja, Profesi, dan Sertifikasi", "Sub-CPMK": "Sub-CPMK-1.7 dan 1.8", "Panduan Skoring": "Telaah dokumen benar 60%; Pemetaan sertifikasi benar 40%", "Skor": 15}
                ]),
            ),
            (
                "uts",
                "Penilaian UTS (Etika Profesi)",
                "Tes tertulis",
                json!([
                    {"No Soal": "1", "Kisi-kisi Soal": "Konsep etika, filsafat, moral, dan norma serta ciri khas profesi", "Pokok Bahasan": "Konsep Etika dan Profesi", "Sub-CPMK": "Sub-CPMK-1.1", "Panduan Skoring": "Jawaban benar bernilai 15 poin", "Skor": 15},
                    {"No Soal": "2", "Kisi-kisi Soal": "Persamaan dan perbedaan profesi dan profesionalisme", "Pokok Bahasan": "Profesi dan Profesionalisme", "Sub-CPMK": "Sub-CPMK-1.1", "Panduan Skoring": "Jawaban benar bernilai 15 poin", "Skor": 15},
                    {"No Soal": "3", "Kisi-kisi Soal": "Sejarah dan perkembangan etika komputer pada era 4.0 dan society 5.0", "Pokok Bahasan": "Etika Komputer", "Sub-CPMK": "Sub-CPMK-1.2", "Panduan Skoring": "Jawaban benar bernilai 15 poin", "Skor": 15},
                    {"No Soal": "4", "Kisi-kisi Soal": "Jenis ancaman TI, cyber crime, IT audit trail, dan IT forensics", "Pokok Bahasan": "Ancaman TI, Audit, dan Forensik", "Sub-CPMK": "Sub-CPMK-1.3", "Panduan Skoring": "Klasifikasi ancaman 10 poin; Analisis kasus 10 poin", "Skor": 20},
                    {"No Soal": "5", "Kisi-kisi Soal": "Perbandingan cyber law, Computer Crime Act, dan Council of Europe Convention on Cybercrime", "Pokok Bahasan": "Cyber Law", "Sub-CPMK": "Sub-CPMK-1.4", "Panduan Skoring": "Jawaban benar bernilai 15 poin", "Skor": 15},
                    {"No Soal": "6", "Kisi-kisi Soal": "Ketentuan hak cipta, perlindungan, pembatasan, dan prosedur pendaftaran HAKI", "Pokok Bahasan": "Hak Cipta dan HAKI", "Sub-CPMK": "Sub-CPMK-1.5", "Panduan Skoring": "Ketentuan benar 10 poin; Prosedur pendaftaran benar 10 poin", "Skor": 20}
                ]),
            ),
            (
                "uas",
                "Penilaian UAS (Etika Profesi)",
                "Tes tertulis",
                json!([
                    {"No Soal": "1", "Kisi-kisi Soal": "Asas, penyelenggaraan, sanksi, dan ketentuan pidana dalam UU Telekomunikasi", "Pokok Bahasan": "UU Telekomunikasi", "Sub-CPMK": "Sub-CPMK-1.6", "Panduan Skoring": "Jawaban benar bernilai 15 poin", "Skor": 15},
                    {"No Soal": "2", "Kisi-kisi Soal": "Ketentuan UU ITE dan peraturan terkait (internet banking) pada studi kasus", "Pokok Bahasan": "UU ITE", "Sub-CPMK": "Sub-CPMK-1.6", "Panduan Skoring": "Ketentuan benar 10 poin; Penerapan kasus benar 10 poin", "Skor": 20},
                    {"No Soal": "3", "Kisi-kisi Soal": "Prosedur pendirian bisnis, kontrak kerja, pengadaan, dan pakta integritas", "Pokok Bahasan": "Bisnis dan Kontrak", "Sub-CPMK": "Sub-CPMK-1.7", "Panduan Skoring": "Jawaban benar bernilai 15 poin", "Skor": 15},
                    {"No Soal": "4", "Kisi-kisi Soal": "Jenis profesi TI serta standar profesi ACM, IEEE, dan Indonesia", "Pokok Bahasan": "Profesi di Bidang TI", "Sub-CPMK": "Sub-CPMK-1.8", "Panduan Skoring": "Jawaban benar bernilai 15 poin", "Skor": 15},
                    {"No Soal": "5", "Kisi-kisi Soal": "Model dan standar profesi antarnegara serta sertifikasi nasional & internasional", "Pokok Bahasan": "Model Profesi dan Sertifikasi", "Sub-CPMK": "Sub-CPMK-1.8", "Panduan Skoring": "Model/standar benar 10 poin; Sertifikasi benar 10 poin", "Skor": 20},
                    {"No Soal": "6", "Kisi-kisi Soal": "Integrity, confidentiality, dan availability pada studi kasus keamanan informasi", "Pokok Bahasan": "Keamanan Informasi (CIA)", "Sub-CPMK": "Sub-CPMK-1.9", "Panduan Skoring": "Jawaban benar bernilai 15 poin", "Skor": 15}
                ]),
            ),
        ] {
            create!(RpsRubrik {
                rps_document_id: rps_ep.id,
                tipe,
                judul,
                teknik_penilaian: Some(teknik.to_string()),
                items_json: items,
            })
            .await?;
        }
    }

    Ok(())
}

async fn backfill_template_rubrics(rps_id: i64, template_id: i64) -> laravel::Result<()> {
    let tpl = RpsTemplate::find_or_fail(template_id).await?;
    let Some(specs) = tpl.schema_json.get("rubric_specs").and_then(|v| v.as_array()) else {
        return Ok(());
    };

    for spec in specs {
        let tipe = spec.get("tipe").and_then(|v| v.as_str()).unwrap_or("");
        if tipe.is_empty() {
            continue;
        }
        let exists = RpsRubrik::query()
            .filter(RpsRubrik::rps_document_id.eq(rps_id) & RpsRubrik::tipe.eq(tipe))
            .first()
            .await?
            .is_some();
        if exists {
            continue;
        }
        let judul = spec.get("judul").and_then(|v| v.as_str()).unwrap_or("Rubrik");
        let teknik = spec
            .get("teknik_penilaian")
            .and_then(|v| v.as_str())
            .unwrap_or("Observasi");
        let items = spec.get("default_items").cloned().unwrap_or_else(|| json!([]));
        create!(RpsRubrik {
            rps_document_id: rps_id,
            tipe,
            judul,
            teknik_penilaian: Some(teknik.to_string()),
            items_json: items,
        })
        .await?;
    }

    Ok(())
}

async fn seed_mk_rubrics_for_doc(rps_id: i64, mk: &MataKuliah) -> laravel::Result<()> {
    let sub_cpmks = SubCpmk::query()
        .filter(SubCpmk::mata_kuliah_id.eq(mk.id))
        .order_by(SubCpmk::urutan.asc())
        .get()
        .await?;

    #[derive(db::FromRow)]
    struct BkIdRow {
        id: i64,
    }
    let bk_rows: Vec<BkIdRow> = db::table("bk_mk_mappings")
        .select(["bahan_kajian_id as id"])
        .filter(db::col("mata_kuliah_id").eq(mk.id))
        .get()
        .await?;
    let bk_ids: Vec<i64> = bk_rows.into_iter().map(|r| r.id).collect();
    let bks = if bk_ids.is_empty() {
        Vec::new()
    } else {
        BahanKajian::query().filter(BahanKajian::id.is_in(bk_ids)).get().await?
    };

    for (tipe, judul, teknik, items) in obe_generator::build_mk_rubrics(mk, &sub_cpmks, &bks) {
        create!(RpsRubrik {
            rps_document_id: rps_id,
            tipe,
            judul,
            teknik_penilaian: Some(teknik),
            items_json: items,
        })
        .await?;
    }
    Ok(())
}
