use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("prodi_profiles", |table| {
            table.id();
            table.string("institusi");
            table.string("jurusan");
            table.string("nama");
            table.string("kode").unique();
            table.string("jenjang");
            table.string("gelar");
            table.string("sk_pembukaan").nullable();
            table.string("akreditasi").nullable();
            table.text("alamat").nullable();
            table.string("website").nullable();
            table.string("kurikulum_nama");
            table.integer("tahun_kurikulum");
            table.text("visi");
            table.jsonb("misi_json");
            table.jsonb("tujuan_json");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("profil_lulusans", |table| {
            table.id();
            table.string("kode").unique();
            table.string("profesi_skkni");
            table.text("deskripsi");
            table.string("kategori").default("Wajib (Keterampilan Khusus)");
            table.string("sumber").default("SKKNI");
            table.integer("urutan").default(1);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("cpl_standars", |table| {
            table.id();
            table.string("kode").unique();
            table.string("kategori");
            table.text("deskripsi");
            table.string("sumber").default("SN DIKTI");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("cpls", |table| {
            table.id();
            table.string("kode").unique();
            table.string("kategori");
            table.text("deskripsi");
            table.string("sumber_dasar").nullable();
            table.string("referensi_sndikti").nullable();
            table.integer("urutan").default(1);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("pl_cpl_mappings", |table| {
            table.id();
            table.foreign_id("profil_lulusan_id").references("profil_lulusans").cascade_on_delete();
            table.foreign_id("cpl_id").references("cpls").cascade_on_delete();
            table.unique(["profil_lulusan_id", "cpl_id"]);
        })
        .await?;

    tx.schema()
        .create("cpl_standar_mappings", |table| {
            table.id();
            table.foreign_id("cpl_id").references("cpls").cascade_on_delete();
            table.foreign_id("cpl_standar_id").references("cpl_standars").cascade_on_delete();
            table.unique(["cpl_id", "cpl_standar_id"]);
        })
        .await?;

    tx.schema()
        .create("bahan_kajians", |table| {
            table.id();
            table.string("kode").unique();
            table.string("nama");
            table.string("kelompok").nullable();
            table.text("deskripsi").nullable();
            table.string("referensi").nullable();
            table.string("sifat").default("Core");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("cpl_bk_mappings", |table| {
            table.id();
            table.foreign_id("cpl_id").references("cpls").cascade_on_delete();
            table.foreign_id("bahan_kajian_id").references("bahan_kajians").cascade_on_delete();
            table.unique(["cpl_id", "bahan_kajian_id"]);
        })
        .await?;

    tx.schema()
        .create("mata_kuliahs", |table| {
            table.id();
            table.string("kode").unique();
            table.string("nama");
            table.string("nama_en").nullable();
            table.integer("sks");
            table.integer("sks_teori").default(1);
            table.integer("sks_praktik").default(0);
            table.integer("semester");
            table.string("sifat").default("Wajib");
            table.string("penyelenggara").default("S");
            table.string("bidang_iabee").nullable();
            table.text("deskripsi").nullable();
            table.text("tujuan").nullable();
            table.foreign_id("dosen_pengampu_id").nullable().references("users").null_on_delete();
            table.timestamps();

            table.index(["semester"]);
        })
        .await?;

    tx.schema()
        .create("bk_mk_mappings", |table| {
            table.id();
            table.foreign_id("bahan_kajian_id").references("bahan_kajians").cascade_on_delete();
            table.foreign_id("mata_kuliah_id").references("mata_kuliahs").cascade_on_delete();
            table.unique(["bahan_kajian_id", "mata_kuliah_id"]);
        })
        .await?;

    tx.schema()
        .create("cpl_mk_mappings", |table| {
            table.id();
            table.foreign_id("cpl_id").references("cpls").cascade_on_delete();
            table.foreign_id("mata_kuliah_id").references("mata_kuliahs").cascade_on_delete();
            table.integer("bobot_kontribusi").default(1);
            table.unique(["cpl_id", "mata_kuliah_id"]);
        })
        .await?;

    tx.schema()
        .create("mk_prerequisites", |table| {
            table.id();
            table.foreign_id("mata_kuliah_id").references("mata_kuliahs").cascade_on_delete();
            table.foreign_id("prerequisite_mk_id").references("mata_kuliahs").cascade_on_delete();
            table.unique(["mata_kuliah_id", "prerequisite_mk_id"]);
        })
        .await?;

    tx.schema()
        .create("cpmks", |table| {
            table.id();
            table.string("kode").unique();
            table.foreign_id("cpl_id").references("cpls").cascade_on_delete();
            table.text("deskripsi");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("cpmk_mk_mappings", |table| {
            table.id();
            table.foreign_id("cpmk_id").references("cpmks").cascade_on_delete();
            table.foreign_id("mata_kuliah_id").references("mata_kuliahs").cascade_on_delete();
            table.double("bobot_persen").default(100.0);
            table.unique(["cpmk_id", "mata_kuliah_id"]);
        })
        .await?;

    tx.schema()
        .create("sub_cpmks", |table| {
            table.id();
            table.foreign_id("mata_kuliah_id").references("mata_kuliahs").cascade_on_delete();
            table.foreign_id("cpmk_id").references("cpmks").cascade_on_delete();
            table.string("kode");
            table.text("uraian");
            table.integer("urutan").default(1);
            table.timestamps();

            table.index(["mata_kuliah_id", "cpmk_id"]);
        })
        .await
}
