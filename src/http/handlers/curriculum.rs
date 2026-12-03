use laravel::auth::Authenticated;
use laravel::db::{self, col, values};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{
    BahanKajian, Cpl, CplStandar, Cpmk, MataKuliah, ProdiProfile, ProfilLulusan, SubCpmk, User, UserPolicy,
};

#[derive(db::FromRow, Serialize)]
pub struct PlCplPair {
    pub profil_lulusan_id: i64,
    pub cpl_id: i64,
}

#[derive(db::FromRow, Serialize)]
pub struct CplBkPair {
    pub cpl_id: i64,
    pub bahan_kajian_id: i64,
}

#[derive(db::FromRow, Serialize)]
pub struct BkMkPair {
    pub bahan_kajian_id: i64,
    pub mata_kuliah_id: i64,
}

#[derive(db::FromRow, Serialize)]
pub struct CplMkPair {
    pub cpl_id: i64,
    pub mata_kuliah_id: i64,
    pub bobot_kontribusi: i32,
}

#[derive(db::FromRow, Serialize)]
pub struct CpmkMkPair {
    pub cpmk_id: i64,
    pub mata_kuliah_id: i64,
    pub bobot_persen: f64,
}

#[derive(db::FromRow, Serialize)]
pub struct PrereqPair {
    pub mata_kuliah_id: i64,
    pub prerequisite_mk_id: i64,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    let prodi = ProdiProfile::query().first().await?;
    let pls = ProfilLulusan::query()
        .order_by(ProfilLulusan::urutan.asc())
        .get()
        .await?;
    let cpl_standars = CplStandar::query().order_by(CplStandar::kode.asc()).get().await?;
    let cpls = Cpl::query().order_by(Cpl::urutan.asc()).get().await?;
    let bks = BahanKajian::query().order_by(BahanKajian::kode.asc()).get().await?;
    let mks = MataKuliah::query()
        .order_by(MataKuliah::semester.asc())
        .order_by(MataKuliah::kode.asc())
        .get()
        .await?;
    let cpmks = Cpmk::query().order_by(Cpmk::kode.asc()).get().await?;
    let sub_cpmks = SubCpmk::query()
        .order_by(SubCpmk::mata_kuliah_id.asc())
        .order_by(SubCpmk::urutan.asc())
        .get()
        .await?;

    let pl_cpl: Vec<PlCplPair> = db::table("pl_cpl_mappings")
        .select(["profil_lulusan_id", "cpl_id"])
        .get()
        .await?;
    let cpl_bk: Vec<CplBkPair> = db::table("cpl_bk_mappings")
        .select(["cpl_id", "bahan_kajian_id"])
        .get()
        .await?;
    let bk_mk: Vec<BkMkPair> = db::table("bk_mk_mappings")
        .select(["bahan_kajian_id", "mata_kuliah_id"])
        .get()
        .await?;
    let cpl_mk: Vec<CplMkPair> = db::table("cpl_mk_mappings")
        .select(["cpl_id", "mata_kuliah_id", "bobot_kontribusi"])
        .get()
        .await?;
    let cpmk_mk: Vec<CpmkMkPair> = db::table("cpmk_mk_mappings")
        .select(["cpmk_id", "mata_kuliah_id", "bobot_persen"])
        .get()
        .await?;
    let prereqs: Vec<PrereqPair> = db::table("mk_prerequisites")
        .select(["mata_kuliah_id", "prerequisite_mk_id"])
        .get()
        .await?;

    Ok(inertia::render(
        "curriculum/Index",
        props! {
            prodi,
            pls,
            cpl_standars,
            cpls,
            bks,
            mks,
            cpmks,
            sub_cpmks,
            mappings => serde_json::json!({
                "pl_cpl": pl_cpl,
                "cpl_bk": cpl_bk,
                "bk_mk": bk_mk,
                "cpl_mk": cpl_mk,
                "cpmk_mk": cpmk_mk,
                "prereqs": prereqs,
            }),
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StorePlInput {
    #[validate(required, max_length(30))]
    pub kode: String,
    #[validate(required, max_length(255))]
    pub profesi_skkni: String,
    #[validate(required)]
    pub deskripsi: String,
    #[validate(required)]
    pub kategori: String,
    #[validate(required)]
    pub sumber: String,
}

pub async fn store_pl(user: Authenticated<User>, Valid(form): Valid<StorePlInput>) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_curriculum, ()).await?;
    let count = ProfilLulusan::query().count().await?;
    create!(ProfilLulusan {
        kode: form.kode.trim(),
        profesi_skkni: form.profesi_skkni.trim(),
        deskripsi: form.deskripsi.trim(),
        kategori: form.kategori.trim(),
        sumber: form.sumber.trim(),
        urutan: (count + 1) as i32,
    })
    .await?;

    Ok(Redirect::back().with("status", "Profil Lulusan berhasil ditambahkan."))
}

pub async fn delete_pl(user: Authenticated<User>, pl: ProfilLulusan) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_curriculum, ()).await?;
    pl.delete().await?;
    Ok(Redirect::back().with("status", "Profil Lulusan dihapus."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCplInput {
    #[validate(required, max_length(30))]
    pub kode: String,
    #[validate(required)]
    pub kategori: String,
    #[validate(required)]
    pub deskripsi: String,
    pub sumber_dasar: Option<String>,
    pub referensi_sndikti: Option<String>,
}

pub async fn store_cpl(user: Authenticated<User>, Valid(form): Valid<StoreCplInput>) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_curriculum, ()).await?;
    let count = Cpl::query().count().await?;
    create!(Cpl {
        kode: form.kode.trim(),
        kategori: form.kategori.trim(),
        deskripsi: form.deskripsi.trim(),
        sumber_dasar: form.sumber_dasar,
        referensi_sndikti: form.referensi_sndikti,
        urutan: (count + 1) as i32,
    })
    .await?;
    Ok(Redirect::back().with("status", "CPL Prodi berhasil ditambahkan."))
}

pub async fn delete_cpl(user: Authenticated<User>, cpl: Cpl) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_curriculum, ()).await?;
    cpl.delete().await?;
    Ok(Redirect::back().with("status", "CPL Prodi dihapus."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct TogglePlCplInput {
    #[validate(required)]
    pub profil_lulusan_id: i64,
    #[validate(required)]
    pub cpl_id: i64,
}

pub async fn toggle_pl_cpl(
    user: Authenticated<User>,
    Valid(form): Valid<TogglePlCplInput>,
) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_curriculum, ()).await?;
    let exists = db::table("pl_cpl_mappings")
        .filter(col("profil_lulusan_id").eq(form.profil_lulusan_id) & col("cpl_id").eq(form.cpl_id))
        .exists()
        .await?;

    if exists {
        db::table("pl_cpl_mappings")
            .filter(col("profil_lulusan_id").eq(form.profil_lulusan_id) & col("cpl_id").eq(form.cpl_id))
            .delete()
            .await?;
    } else {
        db::table("pl_cpl_mappings")
            .insert(values! {
                profil_lulusan_id: form.profil_lulusan_id,
                cpl_id: form.cpl_id,
            })
            .await?;
    }
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreBkInput {
    #[validate(required, max_length(30))]
    pub kode: String,
    #[validate(required, max_length(255))]
    pub nama: String,
    pub kelompok: Option<String>,
    pub deskripsi: Option<String>,
    pub referensi: Option<String>,
    #[validate(required)]
    pub sifat: String,
}

pub async fn store_bk(user: Authenticated<User>, Valid(form): Valid<StoreBkInput>) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_curriculum, ()).await?;
    create!(BahanKajian {
        kode: form.kode.trim(),
        nama: form.nama.trim(),
        kelompok: form.kelompok,
        deskripsi: form.deskripsi,
        referensi: form.referensi,
        sifat: form.sifat.trim(),
    })
    .await?;
    Ok(Redirect::back().with("status", "Bahan Kajian ditambahkan."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreMkInput {
    #[validate(required, max_length(30))]
    pub kode: String,
    #[validate(required, max_length(255))]
    pub nama: String,
    pub nama_en: Option<String>,
    #[validate(min_value(1), max_value(24))]
    pub sks: i32,
    #[validate(min_value(0), max_value(24))]
    pub sks_teori: i32,
    #[validate(min_value(0), max_value(24))]
    pub sks_praktik: i32,
    #[validate(min_value(1), max_value(8))]
    pub semester: i32,
    #[validate(required)]
    pub sifat: String,
    pub deskripsi: Option<String>,
}

pub async fn store_mk(user: Authenticated<User>, Valid(form): Valid<StoreMkInput>) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_curriculum, ()).await?;
    create!(MataKuliah {
        kode: form.kode.trim(),
        nama: form.nama.trim(),
        nama_en: form.nama_en,
        sks: form.sks,
        sks_teori: form.sks_teori,
        sks_praktik: form.sks_praktik,
        semester: form.semester,
        sifat: form.sifat.trim(),
        penyelenggara: "S",
        bidang_iabee: Some("Topik Dasar & Lanjut Computing".to_string()),
        deskripsi: form.deskripsi,
        tujuan: None::<String>,
        dosen_pengampu_id: Some(user.id),
    })
    .await?;
    Ok(Redirect::back().with("status", "Mata Kuliah ditambahkan."))
}

pub async fn update_mk_semester(
    user: Authenticated<User>,
    mut mk: MataKuliah,
    Valid(form): Valid<StoreMkInput>,
) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_curriculum, ()).await?;
    update!(mk {
        nama: form.nama.trim(),
        nama_en: form.nama_en,
        sks: form.sks,
        sks_teori: form.sks_teori,
        sks_praktik: form.sks_praktik,
        semester: form.semester,
        sifat: form.sifat.trim(),
        deskripsi: form.deskripsi,
    })
    .await?;
    Ok(Redirect::back().with("status", "Mata Kuliah diperbarui."))
}

pub async fn delete_mk(user: Authenticated<User>, mk: MataKuliah) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_curriculum, ()).await?;
    mk.delete().await?;
    Ok(Redirect::back().with("status", "Mata Kuliah dihapus."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ToggleCplMkInput {
    #[validate(required)]
    pub cpl_id: i64,
    #[validate(required)]
    pub mata_kuliah_id: i64,
    pub bobot_kontribusi: Option<i32>,
}

pub async fn toggle_cpl_mk(
    user: Authenticated<User>,
    Valid(form): Valid<ToggleCplMkInput>,
) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_curriculum, ()).await?;
    let exists = db::table("cpl_mk_mappings")
        .filter(col("cpl_id").eq(form.cpl_id) & col("mata_kuliah_id").eq(form.mata_kuliah_id))
        .exists()
        .await?;

    if exists {
        db::table("cpl_mk_mappings")
            .filter(col("cpl_id").eq(form.cpl_id) & col("mata_kuliah_id").eq(form.mata_kuliah_id))
            .delete()
            .await?;
    } else {
        db::table("cpl_mk_mappings")
            .insert(values! {
                cpl_id: form.cpl_id,
                mata_kuliah_id: form.mata_kuliah_id,
                bobot_kontribusi: form.bobot_kontribusi.unwrap_or(2),
            })
            .await?;
    }
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct ToggleBkMkInput {
    #[validate(required)]
    pub bahan_kajian_id: i64,
    #[validate(required)]
    pub mata_kuliah_id: i64,
}

pub async fn toggle_bk_mk(user: Authenticated<User>, Valid(form): Valid<ToggleBkMkInput>) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_curriculum, ()).await?;
    let exists = db::table("bk_mk_mappings")
        .filter(col("bahan_kajian_id").eq(form.bahan_kajian_id) & col("mata_kuliah_id").eq(form.mata_kuliah_id))
        .exists()
        .await?;
    if exists {
        db::table("bk_mk_mappings")
            .filter(col("bahan_kajian_id").eq(form.bahan_kajian_id) & col("mata_kuliah_id").eq(form.mata_kuliah_id))
            .delete()
            .await?;
    } else {
        db::table("bk_mk_mappings")
            .insert(values! {
                bahan_kajian_id: form.bahan_kajian_id,
                mata_kuliah_id: form.mata_kuliah_id,
            })
            .await?;
    }
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCpmkInput {
    #[validate(required, max_length(30))]
    pub kode: String,
    #[validate(required)]
    pub cpl_id: i64,
    #[validate(required)]
    pub deskripsi: String,
    pub mata_kuliah_id: Option<i64>,
}

pub async fn store_cpmk(_user: Authenticated<User>, Valid(form): Valid<StoreCpmkInput>) -> laravel::Result<Redirect> {
    let cpmk = match Cpmk::query().filter(Cpmk::kode.eq(form.kode.trim())).first().await? {
        Some(existing) => existing,
        None => {
            create!(Cpmk {
                kode: form.kode.trim(),
                cpl_id: form.cpl_id,
                deskripsi: form.deskripsi.trim(),
            })
            .await?
        }
    };

    if let Some(mk_id) = form.mata_kuliah_id {
        db::table("cpmk_mk_mappings")
            .insert_or_ignore([values! {
                cpmk_id: cpmk.id,
                mata_kuliah_id: mk_id,
                bobot_persen: 100.0,
            }])
            .await?;
    }

    Ok(Redirect::back().with("status", "CPMK disimpan."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreSubCpmkInput {
    #[validate(required)]
    pub mata_kuliah_id: i64,
    #[validate(required)]
    pub cpmk_id: i64,
    pub kode: Option<String>,
    #[validate(required)]
    pub uraian: String,
}

pub async fn store_sub_cpmk(
    _user: Authenticated<User>,
    Valid(form): Valid<StoreSubCpmkInput>,
) -> laravel::Result<Redirect> {
    let cpmk = Cpmk::find_or_fail(form.cpmk_id).await?;
    let count = SubCpmk::query()
        .filter(SubCpmk::mata_kuliah_id.eq(form.mata_kuliah_id) & SubCpmk::cpmk_id.eq(form.cpmk_id))
        .count()
        .await?;
    let next = (count + 1) as i32;
    let kode = form
        .kode
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            let num = cpmk.kode.replace("CPMK", "");
            format!("Sub-CPMK{num}.{next}")
        });

    create!(SubCpmk {
        mata_kuliah_id: form.mata_kuliah_id,
        cpmk_id: form.cpmk_id,
        kode,
        uraian: form.uraian.trim(),
        urutan: next,
    })
    .await?;

    Ok(Redirect::back().with("status", "Sub-CPMK ditambahkan."))
}

pub async fn delete_sub_cpmk(_user: Authenticated<User>, sub: SubCpmk) -> laravel::Result<Redirect> {
    sub.delete().await?;
    Ok(Redirect::back().with("status", "Sub-CPMK dihapus."))
}
