use std::io::{Cursor, Read};

use app::models::{
    BahanKajian, Cpl, Cpmk, MataKuliah, ProdiProfile, Role, RpsDocument, RpsMinggu, RpsPenilaian, RpsRubrik,
    RpsTemplate, SubCpmk, User,
};
use app::services::{docx_analyzer, docx_exporter, obe_generator};
use laravel::http::client::{self, Attachment};
use laravel::model::update;
use laravel::testing::prelude::*;
use zip::ZipArchive;

#[laravel::test]
async fn seeded_trkj_curriculum_and_templates_are_accessible_to_dosen(app: Application) -> laravel::Result<()> {
    let dosen = User::query()
        .filter(User::email.eq("dosen@trkj.politala.ac.id"))
        .first()
        .await?
        .expect("seeded dosen should exist");

    app.get("/")
        .acting_as(&dosen)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("stats.pl", 6)
        .equals("stats.cpl", 10)
        .equals("stats.mk", 45);

    app.get("/curriculum")
        .acting_as(&dosen)
        .await
        .assert_ok()
        .assert_inertia()
        .component("curriculum/Index");

    app.get("/templates")
        .acting_as(&dosen)
        .await
        .assert_ok()
        .assert_inertia()
        .component("templates/Index");

    Ok(())
}

#[laravel::test]
async fn role_authorization_separates_admin_and_dosen(app: Application) -> laravel::Result<()> {
    let dosen = User::query()
        .filter(User::role.eq(Role::Dosen))
        .first()
        .await?
        .expect("seeded dosen");
    let admin = User::query()
        .filter(User::role.eq(Role::Admin))
        .first()
        .await?
        .expect("seeded admin");

    app.get("/settings").acting_as(&dosen).await.assert_forbidden();
    app.post("/curriculum/pl")
        .acting_as(&dosen)
        .json(json!({
            "kode": "PL-99",
            "profesi_skkni": "Test",
            "deskripsi": "Test",
            "kategori": "Wajib",
            "sumber": "SKKNI"
        }))
        .await
        .assert_forbidden();

    app.get("/settings")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/Index");

    Ok(())
}

#[laravel::test]
async fn docx_template_analyzer_distinguishes_old_and_new_rps() {
    let lama_bytes = include_bytes!("../resources/bahan/rps-ganjil/RPS OBE Sistem Operasi Jaringan.docx");
    let baru_bytes = include_bytes!("../resources/bahan/rps-genap/RPS_Multimedia_Revisi.docx");

    let lama = docx_analyzer::analyze_docx(lama_bytes).expect("RPS Lama should parse");
    assert_eq!(lama.evaluation_mode, "pjbl_komponen");
    assert_eq!(lama.semester_type, "ganjil");
    assert!(lama.has_komponen_checklist);
    assert!(lama.cover_analysis.has_cover_page);
    assert!(!lama.cover_analysis.has_cover_table);
    assert_eq!(lama.default_penilaians.len(), 5);
    assert!(lama.required_fields.iter().any(|f| f.key == "penyusun_rps"));

    let baru = docx_analyzer::analyze_docx(baru_bytes).expect("RPS Baru should parse");
    assert_eq!(baru.evaluation_mode, "formatif_sumatif");
    assert_eq!(baru.semester_type, "genap");
    assert!(baru.has_kisi_soal);
    assert!(baru.has_rubrik_sikap);
    assert!(baru.has_rubrik_praktikum);
    assert!(baru.cover_analysis.has_cover_table);
    assert_eq!(baru.default_penilaians.len(), 8);
    assert_eq!(baru.rubric_specs.len(), 7);
    let rubric_types: Vec<&str> = baru.rubric_specs.iter().map(|r| r.tipe.as_str()).collect();
    assert_eq!(
        rubric_types,
        vec![
            "sikap",
            "tugas",
            "uts",
            "uas",
            "kerja_praktikum",
            "laporan_praktikum",
            "ujian_praktikum",
        ]
    );
}

#[laravel::test]
async fn template_database_inputs_and_reanalyze_work(app: Application) -> laravel::Result<()> {
    let admin = User::query()
        .filter(User::email.eq("admin@trkj.politala.ac.id"))
        .first()
        .await?
        .expect("seeded admin");
    let tpl = RpsTemplate::query()
        .filter(RpsTemplate::kode.eq("rps_baru"))
        .first()
        .await?
        .expect("seeded rps_baru");

    app.post(format!("/templates/{}/reanalyze", tpl.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let updated_tpl = RpsTemplate::find_or_fail(tpl.id).await?;
    assert_eq!(updated_tpl.semester_type, "genap");
    assert!(updated_tpl.schema_json.get("cover_analysis").is_some());
    assert!(updated_tpl.schema_json.get("required_fields").is_some());

    app.put(format!("/templates/{}", tpl.id))
        .acting_as(&admin)
        .json(json!({
            "nama": updated_tpl.nama,
            "versi_label": updated_tpl.versi_label,
            "semester_type": "genap",
            "deskripsi": "Teranalisa Cover & 10 Tabel Genap",
            "schema_json": updated_tpl.schema_json,
        }))
        .await
        .assert_redirect();

    let saved = RpsTemplate::find_or_fail(tpl.id).await?;
    assert_eq!(saved.deskripsi.as_deref(), Some("Teranalisa Cover & 10 Tabel Genap"));

    Ok(())
}

#[laravel::test]
async fn rps_export_docx_returns_valid_zip_archive(app: Application) -> laravel::Result<()> {
    let dosen = User::query()
        .filter(User::email.eq("dosen@trkj.politala.ac.id"))
        .first()
        .await?
        .expect("seeded dosen");
    let mm_mk = MataKuliah::query()
        .filter(MataKuliah::kode.eq("EII245304"))
        .first()
        .await?
        .expect("seeded Multimedia");
    let rps = RpsDocument::query()
        .filter(RpsDocument::mata_kuliah_id.eq(mm_mk.id))
        .first()
        .await?
        .expect("seeded Multimedia rps");

    let templates = RpsTemplate::all().await?;
    assert!(templates.len() >= 2);

    let res = app.get(format!("/rps/{}/export-docx", rps.id)).acting_as(&dosen).await;
    res.assert_ok();
    let cd = res.header("content-disposition").unwrap_or_default();
    assert!(cd.contains("Genap_Semester_5_Multimedia.docx"), "got: {cd}");
    assert!(res.text().starts_with("PK"));

    Ok(())
}

#[laravel::test]
async fn rps_export_docx_preserves_template_tables_and_media_while_replacing_text(
    _app: Application,
) -> laravel::Result<()> {
    let prodi = ProdiProfile::query().first().await?.expect("seeded prodi");
    let mk = MataKuliah::query()
        .filter(MataKuliah::kode.eq("EIK241307"))
        .first()
        .await?
        .expect("seeded Jaringan Komputer 1");
    let baru_tpl = RpsTemplate::query()
        .filter(RpsTemplate::kode.eq("rps_baru"))
        .first()
        .await?
        .expect("seeded rps_baru template");
    let lama_tpl = RpsTemplate::query()
        .filter(RpsTemplate::kode.eq("rps_lama"))
        .first()
        .await?
        .expect("seeded rps_lama template");
    let mm_mk = MataKuliah::query()
        .filter(MataKuliah::kode.eq("EII245304"))
        .first()
        .await?
        .expect("seeded Multimedia");
    let rps = RpsDocument::query()
        .filter(RpsDocument::mata_kuliah_id.eq(mm_mk.id))
        .first()
        .await?
        .expect("seeded Multimedia rps");
    let cpls = Cpl::all().await?;
    let sub_cpmks = SubCpmk::query().filter(SubCpmk::mata_kuliah_id.eq(mk.id)).get().await?;
    let cpmk_ids: Vec<i64> = sub_cpmks.iter().map(|s| s.cpmk_id).collect();
    let cpmks: Vec<Cpmk> = Cpmk::all()
        .await?
        .into_iter()
        .filter(|c| cpmk_ids.contains(&c.id))
        .collect();
    let minggus = RpsMinggu::query()
        .filter(RpsMinggu::rps_document_id.eq(rps.id))
        .get()
        .await?;
    let penilaians = RpsPenilaian::query()
        .filter(RpsPenilaian::rps_document_id.eq(rps.id))
        .get()
        .await?;
    let rubriks = RpsRubrik::query()
        .filter(RpsRubrik::rps_document_id.eq(rps.id))
        .get()
        .await?;

    let mut custom_rps = rps.clone();
    custom_rps.penyusun_rps = Some("Arwin Wahyu Saputra, S.Pd., M.Pd.; Liny Mardhiyatirrahmah, M.Pd.".to_string());
    custom_rps.koordinator_mk = Some("Arwin Wahyu Saputra, S.Pd., M.Pd.".to_string());
    custom_rps.dosen_pengampu = Some("Dery Yuswanto Jaya, S.Kom., M.Kom".to_string());
    custom_rps.koordinator_prodi = Some("Ahmad Rusadi Arrahimi, S.Kom., M.Kom.".to_string());
    custom_rps.tahun_cover = Some("2026".to_string());

    let bytes_baru = docx_exporter::export_rps_docx(&docx_exporter::RpsExportData {
        prodi: &prodi,
        mk: &mk,
        template: &baru_tpl,
        rps: &custom_rps,
        cpls: &cpls,
        cpmks: &cpmks,
        sub_cpmks: &sub_cpmks,
        minggus: &minggus,
        penilaians: &penilaians,
        rubriks: &rubriks,
        signatures: Default::default(),
    })
    .expect("export rps_baru docx");

    let mut archive = ZipArchive::new(Cursor::new(&bytes_baru)).expect("valid docx zip");
    assert!(archive.by_name("word/styles.xml").is_ok());
    assert!(archive.by_name("word/media/image1.jpg").is_ok());
    let mut doc_xml = String::new();
    archive
        .by_name("word/document.xml")
        .expect("document.xml")
        .read_to_string(&mut doc_xml)
        .expect("read doc xml");
    assert!(doc_xml.contains("Jaringan Komputer 1"));
    assert!(doc_xml.contains("JARINGAN KOMPUTER 1"));
    assert!(doc_xml.contains("EIK241307"));
    assert!(doc_xml.contains("Arwin Wahyu Saputra, S.Pd., M.Pd."));
    assert!(doc_xml.contains("Dery Yuswanto Jaya, S.Kom., M.Kom"));
    assert!(doc_xml.contains("Ahmad Rusadi Arrahimi, S.Kom., M.Kom."));
    assert!(!doc_xml.contains("Eka Wahyu Sholeha"));

    let schema_baru = docx_analyzer::analyze_docx(&bytes_baru).expect("analyze exported rps_baru");
    assert_eq!(schema_baru.tables.len(), 10);

    let bytes_lama = docx_exporter::export_rps_docx(&docx_exporter::RpsExportData {
        prodi: &prodi,
        mk: &mk,
        template: &lama_tpl,
        rps: &custom_rps,
        cpls: &cpls,
        cpmks: &cpmks,
        sub_cpmks: &sub_cpmks,
        minggus: &minggus,
        penilaians: &penilaians,
        rubriks: &rubriks,
        signatures: Default::default(),
    })
    .expect("export rps_lama docx");

    let mut archive_lama = ZipArchive::new(Cursor::new(&bytes_lama)).expect("valid lama docx zip");
    let mut doc_xml_lama = String::new();
    archive_lama
        .by_name("word/document.xml")
        .expect("lama document.xml")
        .read_to_string(&mut doc_xml_lama)
        .expect("read lama doc xml");
    assert!(doc_xml_lama.contains("MATA KULIAH JARINGAN KOMPUTER 1"));
    assert!(!doc_xml_lama.contains("SISTEM OPERASI JARINGAN"));
    assert!(doc_xml_lama.contains("JURUSAN KOMPUTER"));
    assert!(doc_xml_lama.contains("Arwin Wahyu Saputra, S.Pd., M.Pd."));
    assert!(doc_xml_lama.contains("Dery Yuswanto Jaya, S.Kom., M.Kom"));
    assert!(doc_xml_lama.contains("Ahmad Rusadi Arrahimi, S.Kom., M.Kom."));
    assert!(!doc_xml_lama.contains("Eka Wahyu Sholeha"));
    assert!(!doc_xml_lama.contains("Budi Styawan"));

    let schema_lama = docx_analyzer::analyze_docx(&bytes_lama).expect("analyze exported rps_lama");
    assert_eq!(schema_lama.tables.len(), 4);

    // Apabila dosen_pengampu hanya 1 orang (mis. Budi Styawan saja), hanya 1 tanda tangan & 1 nama yang dipertahankan.
    let mut single_dosen_rps = custom_rps.clone();
    single_dosen_rps.penyusun_rps = Some("Budi Styawan, M.Kom".to_string());
    single_dosen_rps.koordinator_mk = Some("Budi Styawan, M.Kom".to_string());
    single_dosen_rps.dosen_pengampu = Some("Budi Styawan, M.Kom".to_string());
    single_dosen_rps.koordinator_prodi = Some("Ahmad Rusadi Arrahimi, S.Kom., M.Kom.".to_string());
    let bytes_single = docx_exporter::export_rps_docx(&docx_exporter::RpsExportData {
        prodi: &prodi,
        mk: &mk,
        template: &lama_tpl,
        rps: &single_dosen_rps,
        cpls: &cpls,
        cpmks: &cpmks,
        sub_cpmks: &sub_cpmks,
        minggus: &minggus,
        penilaians: &penilaians,
        rubriks: &rubriks,
        signatures: Default::default(),
    })
    .expect("export single dosen rps_lama docx");
    let mut archive_single = ZipArchive::new(Cursor::new(&bytes_single)).expect("valid single dosen docx");
    let mut doc_xml_single = String::new();
    archive_single
        .by_name("word/document.xml")
        .expect("single document.xml")
        .read_to_string(&mut doc_xml_single)
        .expect("read single doc xml");
    assert!(doc_xml_single.contains("Budi Styawan, M.Kom"));
    assert!(!doc_xml_single.contains("Eka Wahyu Sholeha"));
    // Pastikan pada baris Pengesahan sel Dosen Pengampu hanya terdapat tepat 1 drawing saat hanya 1 dosen pengampu.
    assert_eq!(doc_xml_single.matches("r:embed=\"rId16\"").count(), 0);
    assert_eq!(doc_xml_single.matches("r:embed=\"rId17\"").count(), 1);

    Ok(())
}

#[laravel::test]
async fn google_search_and_assessment_scoring_work(app: Application) -> laravel::Result<()> {
    let _guard = client::fake().with(
        "html.duckduckgo.com/*",
        r#"<a class="result__a" href="https://example.org/linux-lab">Panduan Praktikum Linux Server</a><a class="result__snippet">Langkah instalasi Ubuntu Server dan manajemen partisi.</a>"#,
    );

    let dosen = User::query()
        .filter(User::email.eq("dosen@trkj.politala.ac.id"))
        .first()
        .await?
        .expect("seeded dosen");

    app.post("/materials/search-google")
        .acting_as(&dosen)
        .json(json!({ "query": "Linux Server", "mode": "praktek" }))
        .await
        .assert_ok()
        .assert_json_fragment(json!({ "title": "Panduan Praktikum Linux Server" }));

    app.get("/assessments")
        .acting_as(&dosen)
        .await
        .assert_ok()
        .assert_inertia()
        .component("assessments/Index");

    Ok(())
}

#[laravel::test]
async fn seeded_reference_pdf_rps_and_innovative_generator_work(_app: Application) -> laravel::Result<()> {
    let _guard = client::fake().with(
        "html.duckduckgo.com/*",
        r#"<a class="result__a" href="https://example.org/graph-network">Optimasi Topologi Jaringan Menggunakan Algoritma Prim | PDF</a><a class="result__snippet">Penerapan spanning tree dan etika keamanan CIA di infrastruktur kampus.</a>"#,
    );

    let prodi = ProdiProfile::query().first().await?.expect("seeded prodi");
    let md_mk = MataKuliah::query()
        .filter(MataKuliah::kode.eq("PEP241202"))
        .first()
        .await?
        .expect("seeded Matematika Diskrit");
    let ep_mk = MataKuliah::query()
        .filter(MataKuliah::kode.eq("EII245202"))
        .first()
        .await?
        .expect("seeded Etika Profesi");

    let md_rps = RpsDocument::query()
        .filter(RpsDocument::mata_kuliah_id.eq(md_mk.id))
        .first()
        .await?
        .expect("seeded Matematika Diskrit RPS");
    let ep_rps = RpsDocument::query()
        .filter(RpsDocument::mata_kuliah_id.eq(ep_mk.id))
        .first()
        .await?
        .expect("seeded Etika Profesi RPS");
    assert_eq!(md_rps.semester_label, "Ganjil");
    assert_eq!(ep_rps.semester_label, "Genap");

    let md_pen = RpsPenilaian::query()
        .filter(RpsPenilaian::rps_document_id.eq(md_rps.id))
        .get()
        .await?;
    assert_eq!(md_pen.len(), 4);
    assert!((md_pen.iter().map(|p| p.bobot_persen).sum::<f64>() - 100.0).abs() < 0.01);

    let ep_pen = RpsPenilaian::query()
        .filter(RpsPenilaian::rps_document_id.eq(ep_rps.id))
        .get()
        .await?;
    assert_eq!(ep_pen.len(), 4);

    let ep_minggus = RpsMinggu::query()
        .filter(RpsMinggu::rps_document_id.eq(ep_rps.id))
        .order_by(RpsMinggu::urutan.asc())
        .get()
        .await?;
    assert_eq!(ep_minggus.len(), 16);
    assert!(
        ep_minggus[0]
            .bahan_kajian
            .as_deref()
            .unwrap_or("")
            .contains("• Ruang lingkup")
    );

    let ep_rubriks = RpsRubrik::query()
        .filter(RpsRubrik::rps_document_id.eq(ep_rps.id))
        .get()
        .await?;
    assert_eq!(ep_rubriks.len(), 4);

    let tpl_baru = RpsTemplate::find_or_fail(ep_rps.rps_template_id).await?;
    let ep_cpls = Cpl::all().await?;
    let ep_cpmks = Cpmk::all().await?;
    let ep_subs = SubCpmk::query()
        .filter(SubCpmk::mata_kuliah_id.eq(ep_mk.id))
        .get()
        .await?;

    let ep_docx = docx_exporter::export_rps_docx(&docx_exporter::RpsExportData {
        prodi: &prodi,
        mk: &ep_mk,
        template: &tpl_baru,
        rps: &ep_rps,
        cpls: &ep_cpls,
        cpmks: &ep_cpmks,
        sub_cpmks: &ep_subs,
        minggus: &ep_minggus,
        penilaians: &ep_pen,
        rubriks: &ep_rubriks,
        signatures: Default::default(),
    })
    .expect("export Etika Profesi docx");

    let analyzed_ep = docx_analyzer::analyze_docx(&ep_docx).expect("analyze exported Etika Profesi");
    assert_eq!(analyzed_ep.tables.len(), 7);

    let mut archive = ZipArchive::new(Cursor::new(&ep_docx)).expect("zip");
    let mut xml = String::new();
    archive
        .by_name("word/document.xml")
        .expect("doc xml")
        .read_to_string(&mut xml)
        .expect("read");
    assert!(xml.contains("Etika Profesi"));
    assert!(xml.contains("2 SKS (Teori: 2, Praktikum: 0)"));
    assert!(xml.contains("Sikap 10 %"));

    // Verify innovative generator uses DB BahanKajian bullets
    let bks = BahanKajian::query().limit(3).get().await?;
    let draft =
        obe_generator::generate_rps_draft(&ep_mk, &ep_cpls, &ep_cpmks, &ep_subs, &bks, "formatif_sumatif").await?;
    assert!(draft.minggu_plans[0].bahan_kajian.contains("• Ruang lingkup"));
    assert!(draft.minggu_plans[0].bahan_kajian.contains("Algoritma Prim"));
    assert!(!draft.minggu_plans[0].bahan_kajian.contains("| PDF"));
    assert!(!draft.minggu_plans[0].bahan_kajian.contains("|PDF"));
    assert!(draft.minggu_plans[0].pengalaman_belajar.contains("• Mahasiswa"));
    assert!(
        draft.minggu_plans[0]
            .kriteria_penilaian
            .contains("Ketepatan mahasiswa dalam:")
    );
    assert!(draft.minggu_plans[0].indikator_penilaian.contains("Mahasiswa mampu:"));

    Ok(())
}

#[laravel::test]
async fn rps_document_can_be_deleted_from_list(app: Application) -> laravel::Result<()> {
    let dosen = User::query()
        .filter(User::email.eq("dosen@trkj.politala.ac.id"))
        .first()
        .await?
        .expect("seeded dosen");
    let mk = MataKuliah::query().first().await?.expect("seeded mk");
    let tpl = RpsTemplate::query().first().await?.expect("seeded tpl");

    let before_count = RpsDocument::query().count().await?;

    app.post("/rps")
        .acting_as(&dosen)
        .json(json!({
            "mata_kuliah_id": mk.id,
            "rps_template_id": tpl.id,
            "tahun_ajaran": "2025/2026",
            "semester_label": "Ganjil",
            "auto_generate": false
        }))
        .await
        .assert_redirect();

    let created = RpsDocument::query()
        .order_by(RpsDocument::id.desc())
        .first()
        .await?
        .expect("newly created rps");
    assert_eq!(RpsDocument::query().count().await?, before_count + 1);

    app.delete(format!("/rps/{}", created.id))
        .acting_as(&dosen)
        .await
        .assert_redirect();

    assert!(RpsDocument::find(created.id).await?.is_none());
    assert_eq!(RpsDocument::query().count().await?, before_count);

    Ok(())
}

#[laravel::test]
async fn user_profile_edit_ttd_upload_and_docx_embedding_work(app: Application) -> laravel::Result<()> {
    let admin = User::query()
        .filter(User::email.eq("admin@trkj.politala.ac.id"))
        .first()
        .await?
        .expect("seeded admin");
    let dosen = User::query()
        .filter(User::email.eq("dosen@trkj.politala.ac.id"))
        .first()
        .await?
        .expect("seeded dosen");

    let budi = User::query()
        .filter(User::email.eq("budi.styawan@trkj.politala.ac.id"))
        .first()
        .await?
        .expect("seeded Budi Styawan from Excel");
    assert_eq!(budi.nip.as_deref(), Some("199207112025061004"));

    // 1. Admin mengedit nama, NIP, dan jabatan pengguna agar siap dipakai di RPS.
    app.post(format!("/settings/users/{}", dosen.id))
        .acting_as(&admin)
        .form([
            ("name", "Dosen Edit Admin, S.Kom., M.T."),
            ("email", dosen.email.as_str()),
            ("role", "dosen"),
            ("nip", "199901152025069999"),
            ("jabatan", "Lektor Kepala"),
            ("remove_ttd", "false"),
        ])
        .await
        .assert_redirect();

    let updated_by_admin = User::find(dosen.id).await?.expect("updated dosen");
    assert_eq!(updated_by_admin.name, "Dosen Edit Admin, S.Kom., M.T.");
    assert_eq!(updated_by_admin.nip.as_deref(), Some("199901152025069999"));
    assert_eq!(updated_by_admin.jabatan.as_deref(), Some("Lektor Kepala"));

    // 2. Dosen mengedit profil mandiri & mengunggah gambar TTD PNG.
    app.post("/profile")
        .acting_as(&updated_by_admin)
        .form([
            ("name", "Dosen TTD Uji, S.Kom., M.Cs."),
            ("nip", "199608252022032005"),
            ("jabatan", "Dosen Pengampu"),
            ("remove_ttd", "false"),
        ])
        .attach("ttd_file", Attachment::fake_image("ttd.png", 120, 60))
        .await
        .assert_redirect();

    let with_ttd = User::find(dosen.id).await?.expect("dosen with ttd");
    assert_eq!(with_ttd.name, "Dosen TTD Uji, S.Kom., M.Cs.");
    let ttd_rel = with_ttd.ttd_path.clone().expect("ttd_path stored");

    // 3. Endpoint serve TTD mengembalikan image/png.
    let ttd_res = app
        .get(format!("/users/{}/ttd", with_ttd.id))
        .acting_as(&with_ttd)
        .await;
    ttd_res.assert_ok();
    ttd_res.assert_header("content-type", "image/png");

    // 4. Halaman RPS menerima daftar `users` untuk pemilihan penyusun/pengesah.
    let prodi = ProdiProfile::query().first().await?.expect("seeded prodi");
    let mm_mk = MataKuliah::query()
        .filter(MataKuliah::kode.eq("EII245304"))
        .first()
        .await?
        .expect("seeded Multimedia");
    let mut rps = RpsDocument::query()
        .filter(RpsDocument::mata_kuliah_id.eq(mm_mk.id))
        .first()
        .await?
        .expect("seeded Multimedia rps");

    app.get(format!("/rps/{}", rps.id))
        .acting_as(&with_ttd)
        .await
        .assert_ok()
        .assert_inertia()
        .component("rps/Show")
        .has("users");

    // 5. Set dosen pengampu RPS ke pengguna ber-TTD dan verifikasi ekspor DOCX menyematkan TTD & nama baru.
    update!(rps {
        dosen_pengampu: Some("Dosen TTD Uji, S.Kom., M.Cs.".to_string()),
        penyusun_rps: Some("Dosen TTD Uji, S.Kom., M.Cs.".to_string()),
    })
    .await?;

    let export_res = app
        .get(format!("/rps/{}/export-docx", rps.id))
        .acting_as(&with_ttd)
        .await;
    export_res.assert_ok();
    assert!(export_res.text().starts_with("PK"));

    let ttd_bytes = app::http::handlers::settings::read_ttd_bytes(&ttd_rel)?;
    let template = RpsTemplate::find(rps.rps_template_id).await?.expect("template");
    let cpls = Cpl::all().await?;
    let sub_cpmks = SubCpmk::query()
        .filter(SubCpmk::mata_kuliah_id.eq(mm_mk.id))
        .get()
        .await?;
    let cpmk_ids: Vec<i64> = sub_cpmks.iter().map(|s| s.cpmk_id).collect();
    let cpmks: Vec<Cpmk> = Cpmk::all()
        .await?
        .into_iter()
        .filter(|c| cpmk_ids.contains(&c.id))
        .collect();
    let minggus = RpsMinggu::query()
        .filter(RpsMinggu::rps_document_id.eq(rps.id))
        .get()
        .await?;
    let penilaians = RpsPenilaian::query()
        .filter(RpsPenilaian::rps_document_id.eq(rps.id))
        .get()
        .await?;
    let rubriks = RpsRubrik::query()
        .filter(RpsRubrik::rps_document_id.eq(rps.id))
        .get()
        .await?;

    let docx_bytes = docx_exporter::export_rps_docx(&docx_exporter::RpsExportData {
        prodi: &prodi,
        mk: &mm_mk,
        template: &template,
        rps: &rps,
        cpls: &cpls,
        cpmks: &cpmks,
        sub_cpmks: &sub_cpmks,
        minggus: &minggus,
        penilaians: &penilaians,
        rubriks: &rubriks,
        signatures: docx_exporter::RpsSignatures {
            dosen_pengampu: Some(docx_exporter::SignatureAsset {
                ext: "png".to_string(),
                bytes: ttd_bytes,
            }),
            ..Default::default()
        },
    })
    .expect("export docx with TTD");

    let mut archive = ZipArchive::new(Cursor::new(&docx_bytes)).expect("valid docx zip");
    assert!(archive.by_name("word/media/ttd_dosen.png").is_ok());
    let mut doc_xml = String::new();
    archive
        .by_name("word/document.xml")
        .expect("document.xml")
        .read_to_string(&mut doc_xml)
        .expect("read doc xml");
    assert!(doc_xml.contains("Dosen TTD Uji, S.Kom., M.Cs."));

    // Uji 2 dosen pengampu sekaligus dengan 2 gambar TTD berbeda.
    let mut rps_two = rps.clone();
    rps_two.dosen_pengampu = Some("Dosen TTD Uji, S.Kom., M.Cs.; Budi Styawan, M.Kom".to_string());
    let two_bytes = docx_exporter::export_rps_docx(&docx_exporter::RpsExportData {
        prodi: &prodi,
        mk: &mm_mk,
        template: &template,
        rps: &rps_two,
        cpls: &cpls,
        cpmks: &cpmks,
        sub_cpmks: &sub_cpmks,
        minggus: &minggus,
        penilaians: &penilaians,
        rubriks: &rubriks,
        signatures: docx_exporter::RpsSignatures {
            dosen_pengampu: Some(docx_exporter::SignatureAsset {
                ext: "png".to_string(),
                bytes: vec![1, 2, 3, 4],
            }),
            dosen_pengampu_2: Some(docx_exporter::SignatureAsset {
                ext: "png".to_string(),
                bytes: vec![5, 6, 7, 8],
            }),
            ..Default::default()
        },
    })
    .expect("export docx with 2 dosen TTD");
    let mut two_archive = ZipArchive::new(Cursor::new(&two_bytes)).expect("valid 2 dosen docx");
    assert!(two_archive.by_name("word/media/ttd_dosen.png").is_ok());
    assert!(two_archive.by_name("word/media/ttd_dosen_2.png").is_ok());
    let mut two_xml = String::new();
    two_archive
        .by_name("word/document.xml")
        .expect("2 dosen document.xml")
        .read_to_string(&mut two_xml)
        .expect("read 2 dosen xml");
    assert!(two_xml.contains("Dosen TTD Uji, S.Kom., M.Cs."));
    assert!(two_xml.contains("Budi Styawan, M.Kom"));
    assert!(two_xml.contains("rIdTtdDosen"));
    assert!(two_xml.contains("rIdTtdDosen2"));

    // Bersihkan file TTD uji dari storage lokal.
    for candidate in [
        std::path::Path::new(&ttd_rel).to_path_buf(),
        std::path::Path::new("storage/app/private").join(&ttd_rel),
        std::path::Path::new("storage/app").join(&ttd_rel),
    ] {
        let _ = std::fs::remove_file(candidate);
    }

    Ok(())
}

#[laravel::test]
async fn old_rps_upload_preview_and_penguatan_creation_work(app: Application) -> laravel::Result<()> {
    let _guard = client::fake().with(
        "html.duckduckgo.com/*",
        r#"<a class="result__a" href="https://example.org/linux-sec">Hardening Server Linux Terapan | PDF</a><a class="result__snippet">Panduan praktis keamanan SSH dan firewall.</a>"#,
    );

    let dosen = User::query()
        .filter(User::email.eq("dosen@trkj.politala.ac.id"))
        .first()
        .await?
        .expect("seeded dosen");
    let mk = MataKuliah::query()
        .filter(MataKuliah::kode.eq("EIK241307"))
        .first()
        .await?
        .expect("seeded Jaringan Komputer 1");
    let lama_tpl = RpsTemplate::query()
        .filter(RpsTemplate::kode.eq("rps_lama"))
        .first()
        .await?
        .expect("seeded rps_lama");

    app.get("/rps")
        .acting_as(&dosen)
        .await
        .assert_ok()
        .assert_inertia()
        .component("rps/Index")
        .has("mk_contexts");

    // 1. Pratinjau Bahan Kajian dari file RPS lama yang diunggah
    let preview_res = app
        .post("/rps/preview-old-rps")
        .acting_as(&dosen)
        .attach(
            "old_rps_file",
            Attachment::from_path("resources/bahan/rps-ganjil/RPS OBE Sistem Operasi Jaringan.docx"),
        )
        .await;
    preview_res.assert_ok();
    let preview_json = preview_res.json();
    let bk_list = preview_json["unique_bahan_kajians"]
        .as_array()
        .expect("unique_bahan_kajians array");
    assert!(!bk_list.is_empty());
    assert!(
        bk_list
            .iter()
            .any(|v| v.as_str().unwrap_or("").contains("Instalasi Linux Server"))
    );

    // 2. Buat RPS baru dengan upload RPS lama + catatan penguatan + verifikasi nama file download
    app.post("/rps")
        .acting_as(&dosen)
        .form([
            ("mata_kuliah_id", mk.id.to_string()),
            ("rps_template_id", lama_tpl.id.to_string()),
            ("tahun_ajaran", "2025/2026".to_string()),
            ("semester_label", "Ganjil".to_string()),
            ("auto_generate", "true".to_string()),
            ("use_old_rps_bk", "true".to_string()),
            ("penguatan_catatan", "Penguatan Lab Keamanan Linux".to_string()),
        ])
        .attach(
            "old_rps_file",
            Attachment::from_path("resources/bahan/rps-ganjil/RPS OBE Sistem Operasi Jaringan.docx"),
        )
        .await
        .assert_redirect();

    let created = RpsDocument::query()
        .order_by(RpsDocument::id.desc())
        .first()
        .await?
        .expect("created rps with old rps penguatan");
    assert_eq!(created.extra_json["has_old_rps_penguatan"], json!(true));

    let minggus = RpsMinggu::query()
        .filter(RpsMinggu::rps_document_id.eq(created.id))
        .order_by(RpsMinggu::urutan.asc())
        .get()
        .await?;
    assert_eq!(minggus.len(), 15);
    let combined_bk = minggus
        .iter()
        .filter_map(|m| m.bahan_kajian.as_deref())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(combined_bk.contains("Instalasi Linux Server"));
    assert!(combined_bk.contains("Penguatan Lab Keamanan Linux"));
    assert!(!combined_bk.contains("| PDF"));
    assert!(!combined_bk.contains("|PDF"));

    let dl = app
        .get(format!("/rps/{}/export-docx", created.id))
        .acting_as(&dosen)
        .await;
    dl.assert_ok();
    let cd = dl.header("content-disposition").unwrap_or_default();
    assert!(
        cd.contains(&format!("Ganjil_Semester_{}_Jaringan_Komputer_1.docx", mk.semester)),
        "unexpected filename header: {cd}"
    );

    Ok(())
}
