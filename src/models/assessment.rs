use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "kelas_kuliahs")]
pub struct KelasKuliah {
    pub id: i64,
    pub mata_kuliah_id: i64,
    pub rps_document_id: Option<i64>,
    pub dosen_id: Option<i64>,
    pub nama_kelas: String,
    #[default]
    pub tahun_akademik: String,
    #[default]
    pub semester_label: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "mahasiswas")]
pub struct Mahasiswa {
    pub id: i64,
    pub nim: String,
    pub nama: String,
    #[default]
    pub angkatan: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "nilai_mahasiswas")]
pub struct NilaiMahasiswa {
    pub id: i64,
    pub kelas_kuliah_id: i64,
    pub mahasiswa_id: i64,
    pub rps_penilaian_id: i64,
    #[default]
    pub skor: f64,
    pub catatan: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "app_settings")]
pub struct AppSetting {
    pub id: i64,
    pub key: String,
    pub value: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
