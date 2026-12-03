use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::http::{Download, UploadedFile};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{
    BahanAjar, BahanKajian, Cpl, Cpmk, MataKuliah, ModulAjar, ProdiProfile, RpsDocument, RpsMinggu, RpsPenilaian,
    RpsPolicy, RpsRubrik, RpsTemplate, SubCpmk, User,
};
use crate::services::{docx_analyzer, docx_exporter, obe_generator};

#[derive(db::FromRow)]
struct IdRow {
    id: i64,
}

#[derive(db::FromRow)]
struct BkMapRow {
    mata_kuliah_id: i64,
    bahan_kajian_id: i64,
}

#[derive(db::FromRow)]
struct CplMapRow {
    mata_kuliah_id: i64,
    cpl_id: i64,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    let rps_docs = RpsDocument::query()
        .order_by(RpsDocument::updated_at.desc())
        .get()
        .await?;
    let mks = MataKuliah::query()
        .order_by(MataKuliah::semester.asc())
        .order_by(MataKuliah::kode.asc())
        .get()
        .await?;
    let templates = RpsTemplate::query()
        .order_by(RpsTemplate::is_default.desc())
        .order_by(RpsTemplate::id.asc())
        .get()
        .await?;

    let mk_map: HashMap<i64, &MataKuliah> = mks.iter().map(|m| (m.id, m)).collect();
    let tpl_map: HashMap<i64, &RpsTemplate> = templates.iter().map(|t| (t.id, t)).collect();

    let all_bks = BahanKajian::all().await?;
    let all_cpls = Cpl::all().await?;
    let all_subs = SubCpmk::all().await?;
    let bk_map: HashMap<i64, &BahanKajian> = all_bks.iter().map(|b| (b.id, b)).collect();
    let cpl_map: HashMap<i64, &Cpl> = all_cpls.iter().map(|c| (c.id, c)).collect();
    let bk_links: Vec<BkMapRow> = db::table("bk_mk_mappings")
        .select([col("mata_kuliah_id"), col("bahan_kajian_id")])
        .get()
        .await?;
    let cpl_links: Vec<CplMapRow> = db::table("cpl_mk_mappings")
        .select([col("mata_kuliah_id"), col("cpl_id")])
        .get()
        .await?;

    let mut mk_bks: HashMap<i64, Vec<serde_json::Value>> = HashMap::new();
    for link in bk_links {
        if let Some(bk) = bk_map.get(&link.bahan_kajian_id) {
            mk_bks.entry(link.mata_kuliah_id).or_default().push(serde_json::json!({
                "id": bk.id,
                "kode": bk.kode,
                "nama": bk.nama,
                "deskripsi": bk.deskripsi,
            }));
        }
    }
    let mut mk_cpls: HashMap<i64, Vec<String>> = HashMap::new();
    for link in cpl_links {
        if let Some(cpl) = cpl_map.get(&link.cpl_id) {
            mk_cpls.entry(link.mata_kuliah_id).or_default().push(cpl.kode.clone());
        }
    }
    let mut mk_sub_counts: HashMap<i64, usize> = HashMap::new();
    for sub in &all_subs {
        *mk_sub_counts.entry(sub.mata_kuliah_id).or_default() += 1;
    }

    let mk_contexts: HashMap<String, serde_json::Value> = mks
        .iter()
        .map(|m| {
            (
                m.id.to_string(),
                serde_json::json!({
                    "bahan_kajians": mk_bks.get(&m.id).cloned().unwrap_or_default(),
                    "cpls": mk_cpls.get(&m.id).cloned().unwrap_or_default(),
                    "sub_cpmk_count": mk_sub_counts.get(&m.id).copied().unwrap_or(0),
                }),
            )
        })
        .collect();

    let all_minggus = RpsMinggu::all().await?;
    let all_rubriks = RpsRubrik::all().await?;
    let mut minggu_counts: HashMap<i64, usize> = HashMap::new();
    for m in &all_minggus {
        *minggu_counts.entry(m.rps_document_id).or_default() += 1;
    }
    let mut rubrik_counts: HashMap<i64, usize> = HashMap::new();
    for rb in &all_rubriks {
        *rubrik_counts.entry(rb.rps_document_id).or_default() += 1;
    }

    let rps_list: Vec<_> = rps_docs
        .iter()
        .map(|r| {
            let mk = mk_map.get(&r.mata_kuliah_id).copied();
            let tpl = tpl_map.get(&r.rps_template_id).copied();
            serde_json::json!({
                "id": r.id,
                "mata_kuliah_id": r.mata_kuliah_id,
                "mk_kode": mk.map(|m| m.kode.as_str()).unwrap_or("-"),
                "mk_nama": mk.map(|m| m.nama.as_str()).unwrap_or("-"),
                "semester": mk.map(|m| m.semester).unwrap_or(1),
                "sks": mk.map(|m| m.sks).unwrap_or(2),
                "sks_teori": mk.map(|m| m.sks_teori).unwrap_or(1),
                "sks_praktik": mk.map(|m| m.sks_praktik).unwrap_or(1),
                "template_nama": tpl.map(|t| t.nama.as_str()).unwrap_or("-"),
                "template_kode": tpl.map(|t| t.kode.as_str()).unwrap_or("rps_baru"),
                "template_filename": tpl.and_then(|t| t.source_filename.as_deref()).unwrap_or("-"),
                "template_semester_type": tpl.map(|t| t.semester_type.as_str()).unwrap_or("umum"),
                "tahun_ajaran": r.tahun_ajaran,
                "semester_label": r.semester_label,
                "tahun_cover": r.tahun_cover,
                "revisi_ke": r.revisi_ke,
                "dosen_pengampu": r.dosen_pengampu,
                "status": r.status,
                "minggu_count": minggu_counts.get(&r.id).copied().unwrap_or(0),
                "rubrik_count": rubrik_counts.get(&r.id).copied().unwrap_or(0),
            })
        })
        .collect();

    let users = User::query().order_by(User::name.asc()).get().await?;

    Ok(inertia::render(
        "rps/Index",
        props! {
            rps_list,
            mks,
            templates,
            mk_contexts,
            users,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct PreviewOldRpsInput {
    #[validate(required, extensions("docx"), max_kilobytes(15360))]
    pub old_rps_file: UploadedFile,
}

pub async fn preview_old_rps(
    _user: Authenticated<User>,
    Valid(form): Valid<PreviewOldRpsInput>,
) -> laravel::Result<Json<docx_analyzer::OldRpsExtracted>> {
    let bytes = form.old_rps_file.bytes().await?;
    let extracted = docx_analyzer::extract_old_rps_content(&bytes).map_err(laravel::Error::msg)?;
    Ok(Json(extracted))
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateRpsInput {
    #[validate(required)]
    pub mata_kuliah_id: i64,
    #[validate(required)]
    pub rps_template_id: i64,
    #[validate(required)]
    pub tahun_ajaran: String,
    #[validate(required)]
    pub semester_label: String,
    #[serde(default)]
    pub auto_generate: bool,
    #[serde(default)]
    pub use_old_rps_bk: bool,
    pub dosen_pengampu: Option<String>,
    pub dosen_pengampu_2: Option<String>,
    pub penguatan_catatan: Option<String>,
    #[validate(extensions("docx"), max_kilobytes(15360))]
    pub old_rps_file: Option<UploadedFile>,
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<CreateRpsInput>) -> laravel::Result<Redirect> {
    let mk = MataKuliah::find_or_fail(form.mata_kuliah_id).await?;
    let template = RpsTemplate::find_or_fail(form.rps_template_id).await?;
    let prodi = ProdiProfile::query().first().await?;

    let (cpls, cpmks, sub_cpmks, bks) = load_mk_obe_context(mk.id).await?;
    let evaluation_mode = template
        .schema_json
        .get("evaluation_mode")
        .and_then(|v| v.as_str())
        .unwrap_or("formatif_sumatif")
        .to_string();

    let old_rps = match form.old_rps_file {
        Some(file) => {
            let bytes = file.bytes().await?;
            Some(docx_analyzer::extract_old_rps_content(&bytes).map_err(laravel::Error::msg)?)
        }
        None => None,
    };

    let use_old_ref = if form.use_old_rps_bk || old_rps.is_some() {
        old_rps.as_ref()
    } else {
        None
    };

    let draft = if form.auto_generate {
        Some(
            obe_generator::generate_rps_draft_with_penguatan(
                &mk,
                &cpls,
                &cpmks,
                &sub_cpmks,
                &bks,
                &evaluation_mode,
                use_old_ref,
                form.penguatan_catatan.as_deref(),
            )
            .await?,
        )
    } else {
        None
    };

    let tahun_cover = template
        .schema_json
        .get("cover_analysis")
        .and_then(|c| c.get("detected_tahun"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("2026")
        .to_string();

    let dosen_1 = form
        .dosen_pengampu
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(user.name.as_str())
        .to_string();
    let dosen_2 = form
        .dosen_pengampu_2
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case(&dosen_1));
    let combined_dosen = match dosen_2 {
        Some(d2) => format!("{dosen_1}; {d2}"),
        None => dosen_1.clone(),
    };

    let rps = create!(RpsDocument {
        mata_kuliah_id: mk.id,
        rps_template_id: template.id,
        penyusun_id: Some(user.id),
        tahun_ajaran: form.tahun_ajaran.trim(),
        semester_label: form.semester_label.trim(),
        revisi_ke: "00",
        tanggal_pengesahan: Some(tahun_cover.clone()),
        penyusun_rps: Some(combined_dosen.clone()),
        tahun_cover: Some(tahun_cover),
        koordinator_mk: Some(dosen_1.clone()),
        dosen_pengampu: Some(combined_dosen.clone()),
        koordinator_prodi: prodi
            .as_ref()
            .map(|_| "Ahmad Rusadi Arrahimi, S.Kom., M.Kom.".to_string()),
        deskripsi_mk: draft
            .as_ref()
            .map(|d| d.deskripsi_mk.clone())
            .or_else(|| old_rps.as_ref().and_then(|o| o.deskripsi_mk.clone()))
            .or_else(|| mk.deskripsi.clone()),
        tujuan_mk: draft
            .as_ref()
            .map(|d| d.tujuan_mk.clone())
            .or_else(|| old_rps.as_ref().and_then(|o| o.tujuan_mk.clone()))
            .or_else(|| mk.tujuan.clone()),
        pustaka_utama: draft
            .as_ref()
            .map(|d| d.pustaka_utama.clone())
            .or_else(|| old_rps.as_ref().and_then(|o| o.pustaka_utama.clone())),
        pustaka_pendukung: draft
            .as_ref()
            .map(|d| d.pustaka_pendukung.clone())
            .or_else(|| old_rps.as_ref().and_then(|o| o.pustaka_pendukung.clone())),
        media_pembelajaran: draft.as_ref().map(|d| d.media_pembelajaran.clone()),
        team_teaching: Some(combined_dosen),
        status: "draft",
        extra_json: serde_json::json!({
            "evaluation_mode": evaluation_mode,
            "has_old_rps_penguatan": old_rps.is_some(),
            "old_rps_bk_count": old_rps.as_ref().map(|o| o.unique_bahan_kajians.len()).unwrap_or(0),
            "penguatan_catatan": form.penguatan_catatan,
        }),
    })
    .await?;

    // Populate default assessments & rubrics matching template schema_json and MK teori/praktik profile
    seed_default_assessments_from_template(rps.id, &mk, &template, cpmks.first().map(|c| c.id), &evaluation_mode)
        .await?;
    seed_default_rubrics_for_mk(rps.id, &mk, &sub_cpmks, &bks).await?;

    // Populate 16-week plan if auto_generate or from uploaded old RPS
    if let Some(d) = draft {
        for (idx, w) in d.minggu_plans.into_iter().enumerate() {
            create!(RpsMinggu {
                rps_document_id: rps.id,
                sub_cpmk_id: sub_cpmks.get(idx).map(|s| s.id),
                cpmk_id: cpmks.first().map(|c| c.id),
                minggu_ke: w.minggu_ke,
                urutan: (idx + 1) as i32,
                is_ujian: w.is_ujian,
                kemampuan_akhir: w.kemampuan_akhir,
                bahan_kajian: Some(w.bahan_kajian),
                bentuk_pembelajaran: Some(w.bentuk_pembelajaran),
                metode_pembelajaran: Some(w.metode_pembelajaran),
                modalitas: Some(w.modalitas),
                alokasi_waktu: Some(w.alokasi_waktu),
                pengalaman_belajar: Some(w.pengalaman_belajar),
                kriteria_penilaian: Some(w.kriteria_penilaian),
                indikator_penilaian: Some(w.indikator_penilaian),
                bobot_mingguan_json: serde_json::json!({ "bobot": w.bobot_persen, "label": w.bobot_label }),
                bobot_persen: w.bobot_persen,
                referensi: Some(w.referensi),
            })
            .await?;
        }
    } else if let Some(old) = old_rps {
        for (idx, w) in old.weeks.into_iter().enumerate() {
            create!(RpsMinggu {
                rps_document_id: rps.id,
                sub_cpmk_id: sub_cpmks.get(idx).map(|s| s.id),
                cpmk_id: cpmks.first().map(|c| c.id),
                minggu_ke: w.minggu_ke,
                urutan: (idx + 1) as i32,
                is_ujian: w.is_ujian,
                kemampuan_akhir: w.kemampuan_akhir,
                bahan_kajian: Some(w.bahan_kajian),
                bentuk_pembelajaran: Some("Kuliah".to_string()),
                metode_pembelajaran: (!w.metode_pembelajaran.is_empty()).then_some(w.metode_pembelajaran),
                modalitas: Some("-Auditori dan Visual secara daring\n-Kinestetik secara luring".to_string()),
                alokasi_waktu: (!w.alokasi_waktu.is_empty()).then_some(w.alokasi_waktu),
                pengalaman_belajar: None::<String>,
                kriteria_penilaian: None::<String>,
                indikator_penilaian: None::<String>,
                bobot_mingguan_json: serde_json::json!({}),
                bobot_persen: 0.0,
                referensi: (!w.referensi.is_empty()).then_some(w.referensi),
            })
            .await?;
        }
    }

    Ok(redirect!(show, rps.id).with("status", "RPS berhasil dibuat."))
}

pub async fn show(_user: Authenticated<User>, rps: RpsDocument) -> laravel::Result<Page> {
    let prodi = ProdiProfile::query().first().await?;
    let mk = MataKuliah::find_or_fail(rps.mata_kuliah_id).await?;
    let template = RpsTemplate::find_or_fail(rps.rps_template_id).await?;
    let templates = RpsTemplate::all().await?;
    let (cpls, cpmks, sub_cpmks, _bks) = load_mk_obe_context(mk.id).await?;

    let minggus = RpsMinggu::query()
        .filter(RpsMinggu::rps_document_id.eq(rps.id))
        .order_by(RpsMinggu::urutan.asc())
        .get()
        .await?;
    let penilaians = RpsPenilaian::query()
        .filter(RpsPenilaian::rps_document_id.eq(rps.id))
        .order_by(RpsPenilaian::urutan.asc())
        .get()
        .await?;
    let rubriks = RpsRubrik::query()
        .filter(RpsRubrik::rps_document_id.eq(rps.id))
        .order_by(RpsRubrik::id.asc())
        .get()
        .await?;
    let moduls = ModulAjar::query()
        .filter(ModulAjar::rps_document_id.eq(rps.id))
        .order_by(ModulAjar::pertemuan_ke.asc())
        .get()
        .await?;
    let bahans = BahanAjar::query()
        .filter(BahanAjar::rps_document_id.eq(rps.id))
        .order_by(BahanAjar::id.asc())
        .get()
        .await?;
    let users = User::query().order_by(User::name.asc()).get().await?;

    Ok(inertia::render(
        "rps/Show",
        props! {
            prodi,
            rps,
            mk,
            template,
            templates,
            users,
            cpls,
            cpmks,
            sub_cpmks,
            minggus,
            penilaians,
            rubriks,
            moduls,
            bahans,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateRpsInput {
    #[validate(required)]
    pub rps_template_id: i64,
    #[validate(required)]
    pub tahun_ajaran: String,
    #[validate(required)]
    pub semester_label: String,
    #[validate(required)]
    pub revisi_ke: String,
    pub tanggal_pengesahan: Option<String>,
    pub penyusun_rps: Option<String>,
    pub tahun_cover: Option<String>,
    pub koordinator_mk: Option<String>,
    pub dosen_pengampu: Option<String>,
    pub koordinator_prodi: Option<String>,
    pub deskripsi_mk: Option<String>,
    pub tujuan_mk: Option<String>,
    pub pustaka_utama: Option<String>,
    pub pustaka_pendukung: Option<String>,
    pub media_pembelajaran: Option<String>,
    pub team_teaching: Option<String>,
    #[validate(required)]
    pub status: String,
}

pub async fn update_rps(
    user: Authenticated<User>,
    mut rps: RpsDocument,
    Valid(form): Valid<UpdateRpsInput>,
) -> laravel::Result<Redirect> {
    user.authorize(RpsPolicy::manage, &rps).await?;

    update!(rps {
        rps_template_id: form.rps_template_id,
        tahun_ajaran: form.tahun_ajaran.trim(),
        semester_label: form.semester_label.trim(),
        revisi_ke: form.revisi_ke.trim(),
        tanggal_pengesahan: form.tanggal_pengesahan,
        penyusun_rps: form.penyusun_rps,
        tahun_cover: form.tahun_cover,
        koordinator_mk: form.koordinator_mk,
        dosen_pengampu: form.dosen_pengampu,
        koordinator_prodi: form.koordinator_prodi,
        deskripsi_mk: form.deskripsi_mk,
        tujuan_mk: form.tujuan_mk,
        pustaka_utama: form.pustaka_utama,
        pustaka_pendukung: form.pustaka_pendukung,
        media_pembelajaran: form.media_pembelajaran,
        team_teaching: form.team_teaching,
        status: form.status.trim(),
    })
    .await?;

    Ok(Redirect::back().with("status", "Detail RPS berhasil disimpan."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct MingguPayloadItem {
    pub id: Option<i64>,
    pub minggu_ke: String,
    pub is_ujian: bool,
    pub kemampuan_akhir: String,
    pub bahan_kajian: Option<String>,
    pub bentuk_pembelajaran: Option<String>,
    pub metode_pembelajaran: Option<String>,
    pub modalitas: Option<String>,
    pub alokasi_waktu: Option<String>,
    pub pengalaman_belajar: Option<String>,
    pub kriteria_penilaian: Option<String>,
    pub indikator_penilaian: Option<String>,
    pub bobot_persen: f64,
    pub referensi: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveMinggusInput {
    pub items: Vec<MingguPayloadItem>,
}

pub async fn save_minggus(
    user: Authenticated<User>,
    rps: RpsDocument,
    Valid(form): Valid<SaveMinggusInput>,
) -> laravel::Result<Redirect> {
    user.authorize(RpsPolicy::manage, &rps).await?;

    RpsMinggu::query()
        .filter(RpsMinggu::rps_document_id.eq(rps.id))
        .delete()
        .await?;

    for (idx, item) in form.items.into_iter().enumerate() {
        create!(RpsMinggu {
            rps_document_id: rps.id,
            sub_cpmk_id: None::<i64>,
            cpmk_id: None::<i64>,
            minggu_ke: item.minggu_ke,
            urutan: (idx + 1) as i32,
            is_ujian: item.is_ujian,
            kemampuan_akhir: item.kemampuan_akhir,
            bahan_kajian: item.bahan_kajian,
            bentuk_pembelajaran: item.bentuk_pembelajaran,
            metode_pembelajaran: item.metode_pembelajaran,
            modalitas: item.modalitas,
            alokasi_waktu: item.alokasi_waktu,
            pengalaman_belajar: item.pengalaman_belajar,
            kriteria_penilaian: item.kriteria_penilaian,
            indikator_penilaian: item.indikator_penilaian,
            bobot_mingguan_json: serde_json::json!({ "bobot": item.bobot_persen }),
            bobot_persen: item.bobot_persen,
            referensi: item.referensi,
        })
        .await?;
    }

    Ok(Redirect::back().with("status", "Tabel rencana pembelajaran mingguan disimpan."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct PenilaianPayloadItem {
    pub id: Option<i64>,
    pub cpmk_id: Option<i64>,
    pub kategori: String,
    pub bentuk_penilaian: String,
    pub komponen: String,
    pub bobot_persen: f64,
    pub keterangan: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SavePenilaiansInput {
    pub items: Vec<PenilaianPayloadItem>,
}

pub async fn save_penilaians(
    user: Authenticated<User>,
    rps: RpsDocument,
    Valid(form): Valid<SavePenilaiansInput>,
) -> laravel::Result<Redirect> {
    user.authorize(RpsPolicy::manage, &rps).await?;

    let total: f64 = form.items.iter().map(|i| i.bobot_persen).sum();
    if (total - 100.0).abs() > 0.5 {
        return Err(laravel::Error::msg(format!(
            "Total bobot penilaian harus 100% (saat ini {total:.1}%)."
        )));
    }

    let existing = RpsPenilaian::query()
        .filter(RpsPenilaian::rps_document_id.eq(rps.id))
        .get()
        .await?;
    let keep_ids: Vec<i64> = form.items.iter().filter_map(|i| i.id).collect();
    for ex in existing {
        if !keep_ids.contains(&ex.id) {
            ex.delete().await?;
        }
    }

    for (idx, item) in form.items.into_iter().enumerate() {
        if let Some(existing_id) = item.id
            && let Some(mut row) = RpsPenilaian::find(existing_id).await?
        {
            update!(row {
                cpmk_id: item.cpmk_id,
                kategori: item.kategori,
                bentuk_penilaian: item.bentuk_penilaian.clone(),
                komponen: item.komponen,
                bobot_persen: item.bobot_persen,
                teknik_penilaian: Some(item.bentuk_penilaian),
                keterangan: item.keterangan.clone(),
                kriteria: item.keterangan,
                urutan: (idx + 1) as i32,
            })
            .await?;
            continue;
        }
        create!(RpsPenilaian {
            rps_document_id: rps.id,
            cpmk_id: item.cpmk_id,
            kategori: item.kategori,
            bentuk_penilaian: item.bentuk_penilaian.clone(),
            komponen: item.komponen,
            bobot_persen: item.bobot_persen,
            tahap_penilaian: Some("Perkuliahan, Tengah Semester, Akhir Semester".to_string()),
            teknik_penilaian: Some(item.bentuk_penilaian),
            instrumen: Some("Rubrik & Tes".to_string()),
            kriteria: item.keterangan.clone(),
            keterangan: item.keterangan,
            urutan: (idx + 1) as i32,
        })
        .await?;
    }

    Ok(Redirect::back().with("status", "Komposisi bobot penilaian (100%) berhasil disimpan."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveRubrikInput {
    #[validate(required)]
    pub tipe: String,
    #[validate(required)]
    pub judul: String,
    pub teknik_penilaian: Option<String>,
    #[validate(required)]
    pub items_json: serde_json::Value,
}

pub async fn save_rubrik(
    user: Authenticated<User>,
    rps: RpsDocument,
    Valid(form): Valid<SaveRubrikInput>,
) -> laravel::Result<Redirect> {
    user.authorize(RpsPolicy::manage, &rps).await?;

    if let Some(mut existing) = RpsRubrik::query()
        .filter(RpsRubrik::rps_document_id.eq(rps.id) & RpsRubrik::tipe.eq(form.tipe.trim()))
        .first()
        .await?
    {
        update!(existing {
            judul: form.judul.trim(),
            teknik_penilaian: form.teknik_penilaian,
            items_json: form.items_json,
        })
        .await?;
    } else {
        create!(RpsRubrik {
            rps_document_id: rps.id,
            tipe: form.tipe.trim(),
            judul: form.judul.trim(),
            teknik_penilaian: form.teknik_penilaian,
            items_json: form.items_json,
        })
        .await?;
    }

    Ok(Redirect::back().with("status", "Rubrik / Kisi-kisi penilaian disimpan."))
}

pub async fn generate_rubrics(user: Authenticated<User>, rps: RpsDocument) -> laravel::Result<Redirect> {
    user.authorize(RpsPolicy::manage, &rps).await?;
    let mk = MataKuliah::find_or_fail(rps.mata_kuliah_id).await?;
    let (_cpls, _cpmks, sub_cpmks, bks) = load_mk_obe_context(mk.id).await?;

    RpsRubrik::query()
        .filter(RpsRubrik::rps_document_id.eq(rps.id))
        .delete()
        .await?;
    seed_default_rubrics_for_mk(rps.id, &mk, &sub_cpmks, &bks).await?;

    Ok(Redirect::back().with(
        "status",
        "Rubrik Sikap, Kisi-kisi Tugas/UTS/UAS & Praktikum berhasil disesuaikan untuk MK ini.",
    ))
}

pub async fn sync_template(user: Authenticated<User>, mut rps: RpsDocument) -> laravel::Result<Redirect> {
    user.authorize(RpsPolicy::manage, &rps).await?;
    let mk = MataKuliah::find_or_fail(rps.mata_kuliah_id).await?;
    let is_ganjil = mk.semester % 2 == 1;
    let target_kode = if is_ganjil { "rps_lama" } else { "rps_baru" };
    let tpl = RpsTemplate::query()
        .filter(RpsTemplate::kode.eq(target_kode))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Template Ganjil/Genap belum ditemukan."))?;

    let sem_lbl = if is_ganjil { "Ganjil" } else { "Genap" };
    let yr = if is_ganjil { "2025" } else { "2026" };
    update!(rps {
        rps_template_id: tpl.id,
        semester_label: sem_lbl,
        tahun_cover: Some(yr.to_string()),
    })
    .await?;

    Ok(Redirect::back().with(
        "status",
        format!(
            "RPS diselaraskan ke Semester {sem_lbl} ({}).",
            tpl.source_filename.as_deref().unwrap_or(&tpl.nama)
        ),
    ))
}

pub async fn destroy(user: Authenticated<User>, rps: RpsDocument) -> laravel::Result<Redirect> {
    user.authorize(RpsPolicy::manage, &rps).await?;
    rps.delete().await?;
    Ok(redirect!(index).with("status", "Dokumen RPS berhasil dihapus."))
}

pub async fn auto_generate(user: Authenticated<User>, mut rps: RpsDocument) -> laravel::Result<Redirect> {
    user.authorize(RpsPolicy::manage, &rps).await?;
    let mk = MataKuliah::find_or_fail(rps.mata_kuliah_id).await?;
    let template = RpsTemplate::find_or_fail(rps.rps_template_id).await?;
    let (cpls, cpmks, sub_cpmks, bks) = load_mk_obe_context(mk.id).await?;

    let evaluation_mode = template
        .schema_json
        .get("evaluation_mode")
        .and_then(|v| v.as_str())
        .unwrap_or("formatif_sumatif");

    let draft = obe_generator::generate_rps_draft(&mk, &cpls, &cpmks, &sub_cpmks, &bks, evaluation_mode).await?;

    update!(rps {
        deskripsi_mk: Some(draft.deskripsi_mk),
        tujuan_mk: Some(draft.tujuan_mk),
        pustaka_utama: Some(draft.pustaka_utama),
        pustaka_pendukung: Some(draft.pustaka_pendukung),
        media_pembelajaran: Some(draft.media_pembelajaran),
    })
    .await?;

    RpsMinggu::query()
        .filter(RpsMinggu::rps_document_id.eq(rps.id))
        .delete()
        .await?;

    for (idx, w) in draft.minggu_plans.into_iter().enumerate() {
        create!(RpsMinggu {
            rps_document_id: rps.id,
            sub_cpmk_id: sub_cpmks.get(idx).map(|s| s.id),
            cpmk_id: cpmks.first().map(|c| c.id),
            minggu_ke: w.minggu_ke,
            urutan: (idx + 1) as i32,
            is_ujian: w.is_ujian,
            kemampuan_akhir: w.kemampuan_akhir,
            bahan_kajian: Some(w.bahan_kajian),
            bentuk_pembelajaran: Some(w.bentuk_pembelajaran),
            metode_pembelajaran: Some(w.metode_pembelajaran),
            modalitas: Some(w.modalitas),
            alokasi_waktu: Some(w.alokasi_waktu),
            pengalaman_belajar: Some(w.pengalaman_belajar),
            kriteria_penilaian: Some(w.kriteria_penilaian),
            indikator_penilaian: Some(w.indikator_penilaian),
            bobot_mingguan_json: serde_json::json!({ "bobot": w.bobot_persen, "label": w.bobot_label }),
            bobot_persen: w.bobot_persen,
            referensi: Some(w.referensi),
        })
        .await?;
    }

    if RpsPenilaian::query()
        .filter(RpsPenilaian::rps_document_id.eq(rps.id))
        .count()
        .await?
        == 0
    {
        seed_default_assessments_from_template(rps.id, &mk, &template, cpmks.first().map(|c| c.id), evaluation_mode)
            .await?;
    }
    seed_default_rubrics_for_mk(rps.id, &mk, &sub_cpmks, &bks).await?;

    Ok(Redirect::back().with(
        "status",
        "RPS berhasil di-generate otomatis dengan Bahan Kajian terstruktur & studi kasus OBE!",
    ))
}

pub async fn export_docx(_user: Authenticated<User>, rps: RpsDocument) -> laravel::Result<Download> {
    let prodi = ProdiProfile::query()
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Profil prodi belum tersedia."))?;
    let mk = MataKuliah::find_or_fail(rps.mata_kuliah_id).await?;
    let template = RpsTemplate::find_or_fail(rps.rps_template_id).await?;
    let (cpls, cpmks, sub_cpmks, _bks) = load_mk_obe_context(mk.id).await?;
    let minggus = RpsMinggu::query()
        .filter(RpsMinggu::rps_document_id.eq(rps.id))
        .order_by(RpsMinggu::urutan.asc())
        .get()
        .await?;
    let penilaians = RpsPenilaian::query()
        .filter(RpsPenilaian::rps_document_id.eq(rps.id))
        .order_by(RpsPenilaian::urutan.asc())
        .get()
        .await?;
    let rubriks = RpsRubrik::query()
        .filter(RpsRubrik::rps_document_id.eq(rps.id))
        .order_by(RpsRubrik::id.asc())
        .get()
        .await?;
    let users = User::all().await?;
    let signatures = resolve_rps_signatures(&users, &rps);

    let bytes = docx_exporter::export_rps_docx(&docx_exporter::RpsExportData {
        prodi: &prodi,
        mk: &mk,
        template: &template,
        rps: &rps,
        cpls: &cpls,
        cpmks: &cpmks,
        sub_cpmks: &sub_cpmks,
        minggus: &minggus,
        penilaians: &penilaians,
        rubriks: &rubriks,
        signatures,
    })
    .map_err(laravel::Error::msg)?;

    let sem_label = if rps.semester_label.eq_ignore_ascii_case("ganjil") {
        "Ganjil"
    } else if rps.semester_label.eq_ignore_ascii_case("genap") {
        "Genap"
    } else {
        rps.semester_label.trim()
    };
    let safe_mk = mk
        .nama
        .trim()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .split('_')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("_");
    let filename = format!("{sem_label}_Semester_{}_{safe_mk}.docx", mk.semester);
    Ok(Download::new(filename, bytes))
}

fn resolve_rps_signatures(users: &[User], rps: &RpsDocument) -> docx_exporter::RpsSignatures {
    let dosen_parts: Vec<&str> = rps
        .dosen_pengampu
        .as_deref()
        .unwrap_or("")
        .split([';', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    docx_exporter::RpsSignatures {
        penyusun_rps: find_user_signature(users, rps.penyusun_rps.as_deref()),
        koordinator_mk: find_user_signature(users, rps.koordinator_mk.as_deref()),
        dosen_pengampu: find_user_signature(users, dosen_parts.first().copied()),
        dosen_pengampu_2: find_user_signature(users, dosen_parts.get(1).copied()),
        koordinator_prodi: find_user_signature(users, rps.koordinator_prodi.as_deref()),
    }
}

fn find_user_signature(users: &[User], field_val: Option<&str>) -> Option<docx_exporter::SignatureAsset> {
    let raw = field_val?.trim();
    if raw.is_empty() {
        return None;
    }
    let lower = raw.to_lowercase();
    let matched = users
        .iter()
        .find(|u| {
            u.ttd_path.is_some()
                && (u.name.trim().eq_ignore_ascii_case(raw) || lower.contains(&u.name.trim().to_lowercase()))
        })
        .or_else(|| {
            // Also try matching the base name before comma/title if user uploaded TTD
            users.iter().find(|u| {
                let base = u.name.split(',').next().unwrap_or(&u.name).trim().to_lowercase();
                u.ttd_path.is_some() && base.len() >= 4 && lower.contains(&base)
            })
        })?;

    let rel_path = matched.ttd_path.as_deref()?;
    let bytes = crate::http::handlers::settings::read_ttd_bytes(rel_path).ok()?;
    let ext = rel_path.rsplit('.').next().unwrap_or("png").to_string();
    Some(docx_exporter::SignatureAsset { bytes, ext })
}

async fn load_mk_obe_context(mk_id: i64) -> laravel::Result<(Vec<Cpl>, Vec<Cpmk>, Vec<SubCpmk>, Vec<BahanKajian>)> {
    let cpl_rows: Vec<IdRow> = db::table("cpl_mk_mappings")
        .select(["cpl_id as id"])
        .filter(col("mata_kuliah_id").eq(mk_id))
        .get()
        .await?;
    let cpl_ids: Vec<i64> = cpl_rows.into_iter().map(|r| r.id).collect();
    let cpls = if cpl_ids.is_empty() {
        Vec::new()
    } else {
        Cpl::query()
            .filter(Cpl::id.is_in(cpl_ids))
            .order_by(Cpl::urutan.asc())
            .get()
            .await?
    };

    let cpmk_rows: Vec<IdRow> = db::table("cpmk_mk_mappings")
        .select(["cpmk_id as id"])
        .filter(col("mata_kuliah_id").eq(mk_id))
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

    let sub_cpmks = SubCpmk::query()
        .filter(SubCpmk::mata_kuliah_id.eq(mk_id))
        .order_by(SubCpmk::urutan.asc())
        .get()
        .await?;

    let bk_rows: Vec<IdRow> = db::table("bk_mk_mappings")
        .select(["bahan_kajian_id as id"])
        .filter(col("mata_kuliah_id").eq(mk_id))
        .get()
        .await?;
    let bk_ids: Vec<i64> = bk_rows.into_iter().map(|r| r.id).collect();
    let bks = if bk_ids.is_empty() {
        Vec::new()
    } else {
        BahanKajian::query()
            .filter(BahanKajian::id.is_in(bk_ids))
            .order_by(BahanKajian::kode.asc())
            .get()
            .await?
    };

    Ok((cpls, cpmks, sub_cpmks, bks))
}

async fn seed_default_assessments_from_template(
    rps_id: i64,
    mk: &MataKuliah,
    template: &RpsTemplate,
    default_cpmk_id: Option<i64>,
    evaluation_mode: &str,
) -> laravel::Result<()> {
    if evaluation_mode != "pjbl_komponen" && mk.sks_praktik == 0 {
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
                rps_document_id: rps_id,
                cpmk_id: default_cpmk_id,
                kategori: kat,
                bentuk_penilaian: bentuk,
                komponen: komp,
                bobot_persen: bobot,
                tahap_penilaian: Some("Perkuliahan, Tengah Semester, Akhir Semester".to_string()),
                teknik_penilaian: Some(bentuk.to_string()),
                instrumen: Some("Rubrik & Kisi-kisi Soal".to_string()),
                kriteria: Some(ket.to_string()),
                keterangan: Some(ket.to_string()),
                urutan: (idx + 1) as i32,
            })
            .await?;
        }
        return Ok(());
    }

    if let Some(specs) = template
        .schema_json
        .get("default_penilaians")
        .and_then(|v| v.as_array())
        && !specs.is_empty()
    {
        for (idx, spec) in specs.iter().enumerate() {
            let kat = spec.get("kategori").and_then(|v| v.as_str()).unwrap_or("Kuliah");
            let bentuk = spec
                .get("bentuk_penilaian")
                .and_then(|v| v.as_str())
                .unwrap_or("Sumatif");
            let komp = spec.get("komponen").and_then(|v| v.as_str()).unwrap_or("Komponen");
            let bobot = spec.get("bobot_persen").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let ket = spec.get("keterangan").and_then(|v| v.as_str()).unwrap_or("-");
            create!(RpsPenilaian {
                rps_document_id: rps_id,
                cpmk_id: default_cpmk_id,
                kategori: kat,
                bentuk_penilaian: bentuk,
                komponen: komp,
                bobot_persen: bobot,
                tahap_penilaian: Some("Perkuliahan, Tengah Semester, Akhir Semester".to_string()),
                teknik_penilaian: Some(bentuk.to_string()),
                instrumen: Some("Rubrik & Kisi-kisi Soal".to_string()),
                kriteria: Some(ket.to_string()),
                keterangan: Some(ket.to_string()),
                urutan: (idx + 1) as i32,
            })
            .await?;
        }
        return Ok(());
    }

    let items: Vec<(&str, &str, &str, f64, &str)> = if evaluation_mode == "pjbl_komponen" {
        vec![
            (
                "Project Base Learning",
                "Partisipasi",
                "Aktivitas Partisipatif",
                30.0,
                "Keterlibatan aktif & diskusi teknis",
            ),
            (
                "Project Base Learning",
                "Observasi",
                "Hasil Proyek",
                30.0,
                "Implementasi proyek terintegrasi",
            ),
            (
                "Kognitif/Pengetahuan",
                "Penugasan",
                "Tugas",
                10.0,
                "Evaluasi tugas terstruktur",
            ),
            (
                "Kognitif/Pengetahuan",
                "Tes Tulis",
                "UTS",
                15.0,
                "Ujian Tengah Semester",
            ),
            ("Kognitif/Pengetahuan", "Tes Tulis", "UAS", 15.0, "Ujian Akhir Semester"),
        ]
    } else {
        vec![
            ("Kuliah", "Formatif", "Sikap", 5.0, "Kehadiran 50% dan Keaktifan 50%"),
            ("Kuliah", "Sumatif", "Tugas", 15.0, "Rata-rata skor sumatif minimal 50"),
            ("Kuliah", "Sumatif", "UTS", 15.0, "Tes tertulis tengah semester"),
            ("Kuliah", "Sumatif", "UAS", 15.0, "Tes tertulis akhir semester"),
            ("Praktik", "Formatif", "Kerja", 25.0, "Observasi unjuk kerja"),
            (
                "Praktik",
                "Formatif",
                "Laporan Praktikum",
                5.0,
                "Laporan praktikum mingguan",
            ),
            (
                "Praktik",
                "Sumatif",
                "UTS Praktikum",
                10.0,
                "Ujian praktikum tengah semester",
            ),
            (
                "Praktik",
                "Sumatif",
                "UAS Praktikum",
                10.0,
                "Ujian praktikum akhir semester",
            ),
        ]
    };

    for (idx, (kat, bentuk, komp, bobot, ket)) in items.into_iter().enumerate() {
        create!(RpsPenilaian {
            rps_document_id: rps_id,
            cpmk_id: default_cpmk_id,
            kategori: kat,
            bentuk_penilaian: bentuk,
            komponen: komp,
            bobot_persen: bobot,
            tahap_penilaian: Some("Perkuliahan, Tengah Semester, Akhir Semester".to_string()),
            teknik_penilaian: Some(bentuk.to_string()),
            instrumen: Some("Rubrik & Tes".to_string()),
            kriteria: Some(ket.to_string()),
            keterangan: Some(ket.to_string()),
            urutan: (idx + 1) as i32,
        })
        .await?;
    }

    Ok(())
}

async fn seed_default_rubrics_for_mk(
    rps_id: i64,
    mk: &MataKuliah,
    sub_cpmks: &[SubCpmk],
    bks: &[BahanKajian],
) -> laravel::Result<()> {
    for (tipe, judul, teknik, items) in obe_generator::build_mk_rubrics(mk, sub_cpmks, bks) {
        let exists = RpsRubrik::query()
            .filter(RpsRubrik::rps_document_id.eq(rps_id) & RpsRubrik::tipe.eq(tipe.as_str()))
            .first()
            .await?
            .is_some();
        if exists {
            continue;
        }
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
