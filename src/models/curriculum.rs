use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "prodi_profiles")]
pub struct ProdiProfile {
    pub id: i64,
    pub institusi: String,
    pub jurusan: String,
    pub nama: String,
    pub kode: String,
    pub jenjang: String,
    pub gelar: String,
    pub sk_pembukaan: Option<String>,
    pub akreditasi: Option<String>,
    pub alamat: Option<String>,
    pub website: Option<String>,
    pub kurikulum_nama: String,
    pub tahun_kurikulum: i32,
    pub visi: String,
    pub misi_json: serde_json::Value,
    pub tujuan_json: serde_json::Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "profil_lulusans")]
pub struct ProfilLulusan {
    pub id: i64,
    pub kode: String,
    pub profesi_skkni: String,
    pub deskripsi: String,
    #[default]
    pub kategori: String,
    #[default]
    pub sumber: String,
    #[default]
    pub urutan: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "cpl_standars")]
pub struct CplStandar {
    pub id: i64,
    pub kode: String,
    pub kategori: String,
    pub deskripsi: String,
    #[default]
    pub sumber: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "cpls")]
pub struct Cpl {
    pub id: i64,
    pub kode: String,
    pub kategori: String,
    pub deskripsi: String,
    pub sumber_dasar: Option<String>,
    pub referensi_sndikti: Option<String>,
    #[default]
    pub urutan: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "bahan_kajians")]
pub struct BahanKajian {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    pub kelompok: Option<String>,
    pub deskripsi: Option<String>,
    pub referensi: Option<String>,
    #[default]
    pub sifat: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "mata_kuliahs")]
pub struct MataKuliah {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    pub nama_en: Option<String>,
    pub sks: i32,
    #[default]
    pub sks_teori: i32,
    #[default]
    pub sks_praktik: i32,
    pub semester: i32,
    #[default]
    pub sifat: String,
    #[default]
    pub penyelenggara: String,
    pub bidang_iabee: Option<String>,
    pub deskripsi: Option<String>,
    pub tujuan: Option<String>,
    pub dosen_pengampu_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "cpmks")]
pub struct Cpmk {
    pub id: i64,
    pub kode: String,
    pub cpl_id: i64,
    pub deskripsi: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "sub_cpmks")]
pub struct SubCpmk {
    pub id: i64,
    pub mata_kuliah_id: i64,
    pub cpmk_id: i64,
    pub kode: String,
    pub uraian: String,
    #[default]
    pub urutan: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
