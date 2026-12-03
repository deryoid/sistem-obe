use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rps_templates", |table| {
            table.id();
            table.string("nama");
            table.string("kode").unique();
            table.string("versi_label");
            table.text("deskripsi").nullable();
            table.string("source_filename").nullable();
            table.string("file_path").nullable();
            table.jsonb("schema_json");
            table.boolean("is_default").default(false);
            table.foreign_id("created_by").nullable().references("users").null_on_delete();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("rps_documents", |table| {
            table.id();
            table.foreign_id("mata_kuliah_id").references("mata_kuliahs").cascade_on_delete();
            table.foreign_id("rps_template_id").references("rps_templates").restrict_on_delete();
            table.foreign_id("penyusun_id").nullable().references("users").null_on_delete();
            table.string("tahun_ajaran").default("2025/2026");
            table.string("semester_label").default("Ganjil");
            table.string("revisi_ke").default("00");
            table.string("tanggal_pengesahan").nullable();
            table.string("koordinator_mk").nullable();
            table.string("dosen_pengampu").nullable();
            table.string("koordinator_prodi").nullable();
            table.text("deskripsi_mk").nullable();
            table.text("tujuan_mk").nullable();
            table.text("pustaka_utama").nullable();
            table.text("pustaka_pendukung").nullable();
            table.text("media_pembelajaran").nullable();
            table.text("team_teaching").nullable();
            table.string("status").default("draft");
            table.jsonb("extra_json");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("rps_minggus", |table| {
            table.id();
            table.foreign_id("rps_document_id").references("rps_documents").cascade_on_delete();
            table.foreign_id("sub_cpmk_id").nullable().references("sub_cpmks").null_on_delete();
            table.foreign_id("cpmk_id").nullable().references("cpmks").null_on_delete();
            table.string("minggu_ke");
            table.integer("urutan").default(1);
            table.boolean("is_ujian").default(false);
            table.text("kemampuan_akhir");
            table.text("bahan_kajian").nullable();
            table.string("bentuk_pembelajaran").nullable();
            table.string("metode_pembelajaran").nullable();
            table.string("modalitas").nullable();
            table.string("alokasi_waktu").nullable();
            table.text("pengalaman_belajar").nullable();
            table.text("kriteria_penilaian").nullable();
            table.text("indikator_penilaian").nullable();
            table.jsonb("bobot_mingguan_json");
            table.double("bobot_persen").default(0.0);
            table.string("referensi").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("rps_penilaians", |table| {
            table.id();
            table.foreign_id("rps_document_id").references("rps_documents").cascade_on_delete();
            table.foreign_id("cpmk_id").nullable().references("cpmks").null_on_delete();
            table.string("kategori");
            table.string("bentuk_penilaian");
            table.string("komponen");
            table.double("bobot_persen").default(0.0);
            table.string("tahap_penilaian").nullable();
            table.string("teknik_penilaian").nullable();
            table.string("instrumen").nullable();
            table.text("kriteria").nullable();
            table.text("keterangan").nullable();
            table.integer("urutan").default(1);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("rps_rubriks", |table| {
            table.id();
            table.foreign_id("rps_document_id").references("rps_documents").cascade_on_delete();
            table.string("tipe");
            table.string("judul");
            table.string("teknik_penilaian").nullable();
            table.jsonb("items_json");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("modul_ajars", |table| {
            table.id();
            table.foreign_id("rps_document_id").references("rps_documents").cascade_on_delete();
            table.foreign_id("sub_cpmk_id").nullable().references("sub_cpmks").null_on_delete();
            table.foreign_id("created_by").nullable().references("users").null_on_delete();
            table.integer("pertemuan_ke").default(1);
            table.string("judul");
            table.string("jenis").default("jobsheet_praktikum");
            table.text("tujuan_pembelajaran").nullable();
            table.text("alat_bahan").nullable();
            table.text("dasar_teori").nullable();
            table.text("langkah_kerja").nullable();
            table.text("lembar_kerja").nullable();
            table.text("rubrik_evaluasi").nullable();
            table.jsonb("referensi_google_json");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("bahan_ajars", |table| {
            table.id();
            table.foreign_id("rps_document_id").references("rps_documents").cascade_on_delete();
            table.foreign_id("sub_cpmk_id").nullable().references("sub_cpmks").null_on_delete();
            table.foreign_id("created_by").nullable().references("users").null_on_delete();
            table.string("judul");
            table.string("tipe").default("handout");
            table.text("ringkasan").nullable();
            table.text("konten_markdown").nullable();
            table.string("sumber_url").nullable();
            table.string("sumber_judul").nullable();
            table.jsonb("referensi_google_json");
            table.timestamps();
        })
        .await
}
