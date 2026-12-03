use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{assessments, auth, curriculum, dashboard, materials, rps, settings, templates};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
        route.get("/", dashboard::show);

        // Kurikulum OBE 6 Tahap
        route.get("/curriculum", curriculum::index);
        route.post("/curriculum/pl", curriculum::store_pl);
        route.delete("/curriculum/pl/{profil_lulusan}", curriculum::delete_pl);
        route.post("/curriculum/cpl", curriculum::store_cpl);
        route.delete("/curriculum/cpl/{cpl}", curriculum::delete_cpl);
        route.post("/curriculum/pl-cpl/toggle", curriculum::toggle_pl_cpl);
        route.post("/curriculum/bk", curriculum::store_bk);
        route.post("/curriculum/bk-mk/toggle", curriculum::toggle_bk_mk);
        route.post("/curriculum/mk", curriculum::store_mk);
        route.put("/curriculum/mk/{mata_kuliah}", curriculum::update_mk_semester);
        route.delete("/curriculum/mk/{mata_kuliah}", curriculum::delete_mk);
        route.post("/curriculum/cpl-mk/toggle", curriculum::toggle_cpl_mk);
        route.post("/curriculum/cpmk", curriculum::store_cpmk);
        route.post("/curriculum/sub-cpmk", curriculum::store_sub_cpmk);
        route.delete("/curriculum/sub-cpmk/{sub_cpmk}", curriculum::delete_sub_cpmk);

        // Template Analyzer RPS (.docx)
        route.get("/templates", templates::index);
        route.post("/templates", templates::store);
        route.put("/templates/{rps_template}", templates::update_template);
        route.post("/templates/{rps_template}/reanalyze", templates::reanalyze);
        route.post("/templates/{rps_template}/default", templates::set_default);
        route.delete("/templates/{rps_template}", templates::destroy);

        // RPS Builder & Adaptive Export
        route.get("/rps", rps::index);
        route.post("/rps", rps::store);
        route.post("/rps/preview-old-rps", rps::preview_old_rps);
        route.get("/rps/{rps_document}", rps::show);
        route.put("/rps/{rps_document}", rps::update_rps);
        route.delete("/rps/{rps_document}", rps::destroy);
        route.post("/rps/{rps_document}/minggus", rps::save_minggus);
        route.post("/rps/{rps_document}/penilaians", rps::save_penilaians);
        route.post("/rps/{rps_document}/rubriks", rps::save_rubrik);
        route.post("/rps/{rps_document}/generate-rubrics", rps::generate_rubrics);
        route.post("/rps/{rps_document}/sync-template", rps::sync_template);
        route.post("/rps/{rps_document}/auto-generate", rps::auto_generate);
        route.get("/rps/{rps_document}/export-docx", rps::export_docx);

        // Modul Ajar, Bahan Ajar, Google Search & Otomatisasi
        route.get("/materials", materials::index);
        route.post("/materials/search-google", materials::search_google);
        route.post("/materials/generate-modul", materials::generate_modul);
        route.post("/materials/generate-bahan", materials::generate_bahan);
        route.post("/materials/moduls", materials::store_modul);
        route.delete("/materials/moduls/{modul_ajar}", materials::delete_modul);
        route.get(
            "/materials/moduls/{modul_ajar}/export-docx",
            materials::export_modul_docx,
        );
        route.post("/materials/bahans", materials::store_bahan);
        route.delete("/materials/bahans/{bahan_ajar}", materials::delete_bahan);
        route.get(
            "/materials/bahans/{bahan_ajar}/export-docx",
            materials::export_bahan_docx,
        );

        // Tahap 6: Penilaian Mahasiswa & Ketercapaian CPMK / CPL
        route.get("/assessments", assessments::index);
        route.post("/assessments/kelas", assessments::store_kelas);
        route.get("/assessments/{kelas_kuliah}", assessments::show);
        route.post("/assessments/{kelas_kuliah}/students", assessments::store_student);
        route.post("/assessments/{kelas_kuliah}/scores", assessments::save_scores);

        // Profil Saya & TTD (Admin/Dosen) + Pengaturan Admin (Users & API Search/AI)
        route.get("/profile", settings::show_profile);
        route.post("/profile", settings::update_profile);
        route.get("/users/{user}/ttd", settings::serve_ttd);
        route.get("/settings", settings::index);
        route.post("/settings/users", settings::store_user);
        route.post("/settings/users/{user}", settings::update_user);
        route.delete("/settings/users/{user}", settings::delete_user);
        route.post("/settings/api", settings::save_api_settings);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
