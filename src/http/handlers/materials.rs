use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{BahanAjar, MataKuliah, ModulAjar, ProdiProfile, RpsDocument, SubCpmk, User};
use crate::services::obe_generator::{GeneratedBahanDraft, GeneratedModulDraft};
use crate::services::web_search::{self, SearchResult};
use crate::services::{docx_exporter, obe_generator};

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    let rps_docs = RpsDocument::query().order_by(RpsDocument::id.desc()).get().await?;
    let mks = MataKuliah::all().await?;
    let sub_cpmks = SubCpmk::query()
        .order_by(SubCpmk::mata_kuliah_id.asc())
        .order_by(SubCpmk::urutan.asc())
        .get()
        .await?;
    let moduls = ModulAjar::query()
        .order_by(ModulAjar::pertemuan_ke.asc())
        .order_by(ModulAjar::id.desc())
        .get()
        .await?;
    let bahans = BahanAjar::query().order_by(BahanAjar::id.desc()).get().await?;

    let mk_map: HashMap<i64, &MataKuliah> = mks.iter().map(|m| (m.id, m)).collect();
    let rps_options: Vec<_> = rps_docs
        .iter()
        .map(|r| {
            let mk = mk_map.get(&r.mata_kuliah_id).copied();
            serde_json::json!({
                "id": r.id,
                "mata_kuliah_id": r.mata_kuliah_id,
                "mk_kode": mk.map(|m| m.kode.as_str()).unwrap_or("-"),
                "mk_nama": mk.map(|m| m.nama.as_str()).unwrap_or("-"),
                "semester": mk.map(|m| m.semester).unwrap_or(1),
            })
        })
        .collect();

    Ok(inertia::render(
        "materials/Index",
        props! {
            rps_options,
            sub_cpmks,
            moduls,
            bahans,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct GoogleSearchInput {
    #[validate(required, max_length(200))]
    pub query: String,
    #[validate(required)]
    pub mode: String,
}

pub async fn search_google(
    _user: Authenticated<User>,
    Valid(form): Valid<GoogleSearchInput>,
) -> laravel::Result<Json<Vec<SearchResult>>> {
    let results = web_search::search_web(form.query.trim(), form.mode.trim()).await?;
    Ok(Json(results))
}

#[laravel::input]
#[validate(authenticated)]
pub struct GenerateModulInput {
    #[validate(required)]
    pub rps_document_id: i64,
    pub sub_cpmk_id: Option<i64>,
    #[validate(min_value(1), max_value(16))]
    pub pertemuan_ke: i32,
    #[validate(required, max_length(255))]
    pub topik: String,
    #[validate(required)]
    pub jenis: String,
}

pub async fn generate_modul(
    _user: Authenticated<User>,
    Valid(form): Valid<GenerateModulInput>,
) -> laravel::Result<Json<GeneratedModulDraft>> {
    let rps = RpsDocument::find_or_fail(form.rps_document_id).await?;
    let mk = MataKuliah::find_or_fail(rps.mata_kuliah_id).await?;
    let sub = match form.sub_cpmk_id {
        Some(id) => SubCpmk::find(id).await?,
        None => None,
    };

    let draft = obe_generator::generate_modul_draft(
        &mk,
        form.topik.trim(),
        sub.as_ref(),
        form.pertemuan_ke,
        form.jenis.trim(),
    )
    .await?;

    Ok(Json(draft))
}

#[laravel::input]
#[validate(authenticated)]
pub struct GenerateBahanInput {
    #[validate(required)]
    pub rps_document_id: i64,
    pub sub_cpmk_id: Option<i64>,
    #[validate(required, max_length(255))]
    pub topik: String,
    #[validate(required)]
    pub tipe: String,
}

pub async fn generate_bahan(
    _user: Authenticated<User>,
    Valid(form): Valid<GenerateBahanInput>,
) -> laravel::Result<Json<GeneratedBahanDraft>> {
    let rps = RpsDocument::find_or_fail(form.rps_document_id).await?;
    let mk = MataKuliah::find_or_fail(rps.mata_kuliah_id).await?;
    let sub = match form.sub_cpmk_id {
        Some(id) => SubCpmk::find(id).await?,
        None => None,
    };

    let draft = obe_generator::generate_bahan_draft(&mk, form.topik.trim(), sub.as_ref(), form.tipe.trim()).await?;

    Ok(Json(draft))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreModulInput {
    #[validate(required)]
    pub rps_document_id: i64,
    pub sub_cpmk_id: Option<i64>,
    #[validate(min_value(1), max_value(16))]
    pub pertemuan_ke: i32,
    #[validate(required, max_length(255))]
    pub judul: String,
    #[validate(required)]
    pub jenis: String,
    pub tujuan_pembelajaran: Option<String>,
    pub alat_bahan: Option<String>,
    pub dasar_teori: Option<String>,
    pub langkah_kerja: Option<String>,
    pub lembar_kerja: Option<String>,
    pub rubrik_evaluasi: Option<String>,
    pub referensi_google_json: Option<serde_json::Value>,
}

pub async fn store_modul(user: Authenticated<User>, Valid(form): Valid<StoreModulInput>) -> laravel::Result<Redirect> {
    create!(ModulAjar {
        rps_document_id: form.rps_document_id,
        sub_cpmk_id: form.sub_cpmk_id,
        created_by: Some(user.id),
        pertemuan_ke: form.pertemuan_ke,
        judul: form.judul.trim(),
        jenis: form.jenis.trim(),
        tujuan_pembelajaran: form.tujuan_pembelajaran,
        alat_bahan: form.alat_bahan,
        dasar_teori: form.dasar_teori,
        langkah_kerja: form.langkah_kerja,
        lembar_kerja: form.lembar_kerja,
        rubrik_evaluasi: form.rubrik_evaluasi,
        referensi_google_json: form.referensi_google_json.unwrap_or_else(|| serde_json::json!([])),
    })
    .await?;

    Ok(Redirect::back().with("status", "Modul Ajar / Jobsheet berhasil disimpan."))
}

pub async fn delete_modul(_user: Authenticated<User>, modul: ModulAjar) -> laravel::Result<Redirect> {
    modul.delete().await?;
    Ok(Redirect::back().with("status", "Modul Ajar dihapus."))
}

pub async fn export_modul_docx(_user: Authenticated<User>, modul: ModulAjar) -> laravel::Result<Download> {
    let prodi = ProdiProfile::query()
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Profil prodi tidak ditemukan."))?;
    let rps = RpsDocument::find_or_fail(modul.rps_document_id).await?;
    let mk = MataKuliah::find_or_fail(rps.mata_kuliah_id).await?;

    let bytes = docx_exporter::export_modul_docx(&prodi, &mk, &modul).map_err(laravel::Error::msg)?;
    let filename = format!("Modul_{}_P{}.docx", mk.kode, modul.pertemuan_ke);
    Ok(Download::new(filename, bytes))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreBahanInput {
    #[validate(required)]
    pub rps_document_id: i64,
    pub sub_cpmk_id: Option<i64>,
    #[validate(required, max_length(255))]
    pub judul: String,
    #[validate(required)]
    pub tipe: String,
    pub ringkasan: Option<String>,
    pub konten_markdown: Option<String>,
    pub sumber_url: Option<String>,
    pub sumber_judul: Option<String>,
    pub referensi_google_json: Option<serde_json::Value>,
}

pub async fn store_bahan(user: Authenticated<User>, Valid(form): Valid<StoreBahanInput>) -> laravel::Result<Redirect> {
    create!(BahanAjar {
        rps_document_id: form.rps_document_id,
        sub_cpmk_id: form.sub_cpmk_id,
        created_by: Some(user.id),
        judul: form.judul.trim(),
        tipe: form.tipe.trim(),
        ringkasan: form.ringkasan,
        konten_markdown: form.konten_markdown,
        sumber_url: form.sumber_url,
        sumber_judul: form.sumber_judul,
        referensi_google_json: form.referensi_google_json.unwrap_or_else(|| serde_json::json!([])),
    })
    .await?;

    Ok(Redirect::back().with("status", "Bahan Ajar berhasil disimpan."))
}

pub async fn delete_bahan(_user: Authenticated<User>, bahan: BahanAjar) -> laravel::Result<Redirect> {
    bahan.delete().await?;
    Ok(Redirect::back().with("status", "Bahan Ajar dihapus."))
}

pub async fn export_bahan_docx(_user: Authenticated<User>, bahan: BahanAjar) -> laravel::Result<Download> {
    let prodi = ProdiProfile::query()
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Profil prodi tidak ditemukan."))?;
    let rps = RpsDocument::find_or_fail(bahan.rps_document_id).await?;
    let mk = MataKuliah::find_or_fail(rps.mata_kuliah_id).await?;

    let bytes = docx_exporter::export_bahan_docx(&prodi, &mk, &bahan).map_err(laravel::Error::msg)?;
    let filename = format!("BahanAjar_{}_{}.docx", mk.kode, bahan.id);
    Ok(Download::new(filename, bytes))
}
