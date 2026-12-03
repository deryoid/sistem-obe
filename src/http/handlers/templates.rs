use std::path::Path;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{RpsDocument, RpsTemplate, User, UserPolicy};
use crate::services::docx_analyzer;

const FALLBACK_RPS_LAMA: &[u8] =
    include_bytes!("../../../resources/bahan/rps-ganjil/RPS OBE Sistem Operasi Jaringan.docx");
const FALLBACK_RPS_BARU: &[u8] = include_bytes!("../../../resources/bahan/rps-genap/RPS_Multimedia_Revisi.docx");

pub async fn index(_user: Authenticated<User>) -> laravel::Result<Page> {
    let templates = RpsTemplate::query()
        .order_by(RpsTemplate::is_default.desc())
        .order_by(RpsTemplate::id.asc())
        .get()
        .await?;

    Ok(inertia::render("templates/Index", props! { templates }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UploadTemplateInput {
    #[validate(required, max_length(200))]
    pub nama: String,
    #[validate(required, max_length(80))]
    pub versi_label: String,
    pub semester_type: Option<String>,
    pub deskripsi: Option<String>,
    #[validate(required, extensions("docx"), max_kilobytes(10240))]
    pub template_file: UploadedFile,
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<UploadTemplateInput>) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_templates, ()).await?;

    let bytes = form.template_file.bytes().await?;
    let mut analyzed = docx_analyzer::analyze_docx(&bytes).map_err(laravel::Error::msg)?;
    if let Some(st) = form
        .semester_type
        .as_deref()
        .map(str::trim)
        .filter(|s| matches!(*s, "ganjil" | "genap" | "umum"))
    {
        analyzed.semester_type = st.to_string();
    }

    let filename = form.template_file.client_name().to_string();
    let stored_path = form.template_file.store("rps-templates").await?;

    let base_slug = form
        .nama
        .to_lowercase()
        .replace(|c: char| !c.is_ascii_alphanumeric(), "_")
        .trim_matches('_')
        .to_string();
    let kode = format!("{base_slug}_{}", laravel::now().timestamp().as_second());
    let semester_type = analyzed.semester_type.clone();

    create!(RpsTemplate {
        nama: form.nama.trim(),
        kode,
        versi_label: form.versi_label.trim(),
        deskripsi: form.deskripsi,
        semester_type,
        source_filename: Some(filename),
        file_path: Some(stored_path),
        schema_json: serde_json::to_value(&analyzed).unwrap_or_default(),
        is_default: false,
        created_by: Some(user.id),
    })
    .await?;

    Ok(Redirect::back().with(
        "status",
        "Template DOCX berhasil dianalisa (Cover & Tabel) dan disimpan.",
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTemplateInput {
    #[validate(required, max_length(200))]
    pub nama: String,
    #[validate(required, max_length(80))]
    pub versi_label: String,
    #[validate(required)]
    pub semester_type: String,
    pub deskripsi: Option<String>,
    #[validate(required)]
    pub schema_json: serde_json::Value,
}

pub async fn update_template(
    user: Authenticated<User>,
    mut template: RpsTemplate,
    Valid(form): Valid<UpdateTemplateInput>,
) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_templates, ()).await?;

    let st = match form.semester_type.trim() {
        "ganjil" | "genap" | "umum" => form.semester_type.trim().to_string(),
        _ => "umum".to_string(),
    };

    let mut schema = form.schema_json;
    if let Some(obj) = schema.as_object_mut() {
        obj.insert("semester_type".to_string(), serde_json::Value::String(st.clone()));
    }

    update!(template {
        nama: form.nama.trim(),
        versi_label: form.versi_label.trim(),
        semester_type: st,
        deskripsi: form.deskripsi,
        schema_json: schema,
    })
    .await?;

    Ok(Redirect::back().with(
        "status",
        "Konfigurasi & inputan template berhasil disimpan ke database.",
    ))
}

pub async fn reanalyze(user: Authenticated<User>, mut template: RpsTemplate) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_templates, ()).await?;

    let bytes = load_template_bytes(&template)?;
    let mut analyzed = docx_analyzer::analyze_docx(&bytes).map_err(laravel::Error::msg)?;
    if matches!(template.semester_type.as_str(), "ganjil" | "genap") {
        analyzed.semester_type = template.semester_type.clone();
    }

    update!(template {
        semester_type: analyzed.semester_type.clone(),
        schema_json: serde_json::to_value(&analyzed).unwrap_or_default(),
    })
    .await?;

    Ok(Redirect::back().with(
        "status",
        "Cover dan seluruh tabel template berhasil dianalisa ulang ke database.",
    ))
}

pub async fn set_default(user: Authenticated<User>, mut template: RpsTemplate) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_templates, ()).await?;

    RpsTemplate::query()
        .update_values(laravel::db::values! { is_default: false })
        .await?;
    update!(template { is_default: true }).await?;

    Ok(Redirect::back().with("status", "Template default RPS diperbarui."))
}

pub async fn destroy(user: Authenticated<User>, template: RpsTemplate) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_templates, ()).await?;

    if template.is_default {
        return Err(laravel::Error::msg("Template default tidak dapat dihapus."));
    }
    let in_use = RpsDocument::query()
        .filter(RpsDocument::rps_template_id.eq(template.id))
        .count()
        .await?;
    if in_use > 0 {
        return Err(laravel::Error::msg(format!(
            "Template sedang digunakan oleh {in_use} dokumen RPS."
        )));
    }

    template.delete().await?;
    Ok(Redirect::back().with("status", "Template berhasil dihapus."))
}

fn load_template_bytes(template: &RpsTemplate) -> laravel::Result<Vec<u8>> {
    if let Some(ref rel_path) = template.file_path {
        for candidate in [
            Path::new(rel_path).to_path_buf(),
            Path::new("storage/app/private").join(rel_path),
            Path::new("storage/app").join(rel_path),
        ] {
            if candidate.is_file() {
                return std::fs::read(candidate).map_err(laravel::Error::from);
            }
        }
    }

    if template.kode == "rps_lama" || template.semester_type == "ganjil" {
        Ok(FALLBACK_RPS_LAMA.to_vec())
    } else {
        Ok(FALLBACK_RPS_BARU.to_vec())
    }
}
