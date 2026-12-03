use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("kelas_kuliahs", |table| {
            table.id();
            table.foreign_id("mata_kuliah_id").references("mata_kuliahs").cascade_on_delete();
            table.foreign_id("rps_document_id").nullable().references("rps_documents").null_on_delete();
            table.foreign_id("dosen_id").nullable().references("users").null_on_delete();
            table.string("nama_kelas");
            table.string("tahun_akademik").default("2025/2026");
            table.string("semester_label").default("Genap");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("mahasiswas", |table| {
            table.id();
            table.string("nim").unique();
            table.string("nama");
            table.integer("angkatan").default(2024);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("kelas_mahasiswas", |table| {
            table.id();
            table.foreign_id("kelas_kuliah_id").references("kelas_kuliahs").cascade_on_delete();
            table.foreign_id("mahasiswa_id").references("mahasiswas").cascade_on_delete();
            table.unique(["kelas_kuliah_id", "mahasiswa_id"]);
        })
        .await?;

    tx.schema()
        .create("nilai_mahasiswas", |table| {
            table.id();
            table.foreign_id("kelas_kuliah_id").references("kelas_kuliahs").cascade_on_delete();
            table.foreign_id("mahasiswa_id").references("mahasiswas").cascade_on_delete();
            table.foreign_id("rps_penilaian_id").references("rps_penilaians").cascade_on_delete();
            table.double("skor").default(0.0);
            table.text("catatan").nullable();
            table.timestamps();

            table.unique(["kelas_kuliah_id", "mahasiswa_id", "rps_penilaian_id"]);
        })
        .await?;

    tx.schema()
        .create("app_settings", |table| {
            table.id();
            table.string("key").unique();
            table.text("value").nullable();
            table.timestamps();
        })
        .await
}
