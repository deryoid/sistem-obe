use laravel::auth::{Access, policy};
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::{Role, User};

#[model(table = "rps_templates")]
pub struct RpsTemplate {
    pub id: i64,
    pub nama: String,
    pub kode: String,
    pub versi_label: String,
    pub deskripsi: Option<String>,
    #[default]
    pub semester_type: String,
    pub source_filename: Option<String>,
    pub file_path: Option<String>,
    pub schema_json: serde_json::Value,
    #[default]
    pub is_default: bool,
    pub created_by: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "rps_documents")]
pub struct RpsDocument {
    pub id: i64,
    pub mata_kuliah_id: i64,
    pub rps_template_id: i64,
    pub penyusun_id: Option<i64>,
    #[default]
    pub tahun_ajaran: String,
    #[default]
    pub semester_label: String,
    #[default]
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
    #[default]
    pub status: String,
    pub extra_json: serde_json::Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "rps_minggus")]
pub struct RpsMinggu {
    pub id: i64,
    pub rps_document_id: i64,
    pub sub_cpmk_id: Option<i64>,
    pub cpmk_id: Option<i64>,
    pub minggu_ke: String,
    #[default]
    pub urutan: i32,
    #[default]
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
    pub bobot_mingguan_json: serde_json::Value,
    #[default]
    pub bobot_persen: f64,
    pub referensi: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "rps_penilaians")]
pub struct RpsPenilaian {
    pub id: i64,
    pub rps_document_id: i64,
    pub cpmk_id: Option<i64>,
    pub kategori: String,
    pub bentuk_penilaian: String,
    pub komponen: String,
    #[default]
    pub bobot_persen: f64,
    pub tahap_penilaian: Option<String>,
    pub teknik_penilaian: Option<String>,
    pub instrumen: Option<String>,
    pub kriteria: Option<String>,
    pub keterangan: Option<String>,
    #[default]
    pub urutan: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "rps_rubriks")]
pub struct RpsRubrik {
    pub id: i64,
    pub rps_document_id: i64,
    pub tipe: String,
    pub judul: String,
    pub teknik_penilaian: Option<String>,
    pub items_json: serde_json::Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "modul_ajars")]
pub struct ModulAjar {
    pub id: i64,
    pub rps_document_id: i64,
    pub sub_cpmk_id: Option<i64>,
    pub created_by: Option<i64>,
    #[default]
    pub pertemuan_ke: i32,
    pub judul: String,
    #[default]
    pub jenis: String,
    pub tujuan_pembelajaran: Option<String>,
    pub alat_bahan: Option<String>,
    pub dasar_teori: Option<String>,
    pub langkah_kerja: Option<String>,
    pub lembar_kerja: Option<String>,
    pub rubrik_evaluasi: Option<String>,
    pub referensi_google_json: serde_json::Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "bahan_ajars")]
pub struct BahanAjar {
    pub id: i64,
    pub rps_document_id: i64,
    pub sub_cpmk_id: Option<i64>,
    pub created_by: Option<i64>,
    pub judul: String,
    #[default]
    pub tipe: String,
    pub ringkasan: Option<String>,
    pub konten_markdown: Option<String>,
    pub sumber_url: Option<String>,
    pub sumber_judul: Option<String>,
    pub referensi_google_json: serde_json::Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct RpsPolicy;

#[policy]
impl RpsPolicy {
    pub fn manage(user: &User, rps: &RpsDocument) -> Access {
        if user.role == Role::Admin || rps.penyusun_id.is_none() || rps.penyusun_id == Some(user.id) {
            Access::allow()
        } else {
            Access::deny("Anda hanya dapat mengubah RPS yang Anda susun atau sebagai Admin.")
        }
    }
}
