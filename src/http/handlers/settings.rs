use std::path::Path;

use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::http::{Response, UploadedFile};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{AppSetting, Role, User, UserPolicy};

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::manage_users, ()).await?;

    let users = User::query().order_by(User::id.asc()).get().await?;
    let settings = AppSetting::all().await?;

    let mut setting_map = serde_json::Map::new();
    for s in settings {
        setting_map.insert(s.key, serde_json::json!(s.value.unwrap_or_default()));
    }

    Ok(inertia::render(
        "settings/Index",
        props! {
            users,
            api_settings => serde_json::Value::Object(setting_map),
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreUserInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, min_length(6))]
    pub password: Password,
    #[validate(required)]
    pub role: String,
    pub nip: Option<String>,
    pub jabatan: Option<String>,
    #[validate(extensions("png", "jpg", "jpeg", "webp"), max_kilobytes(2048))]
    pub ttd_file: Option<UploadedFile>,
}

pub async fn store_user(user: Authenticated<User>, Valid(form): Valid<StoreUserInput>) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_users, ()).await?;

    let role = if form.role == "admin" { Role::Admin } else { Role::Dosen };
    let ttd_path = match form.ttd_file {
        Some(file) => Some(file.store("ttd-users").await?),
        None => None,
    };

    create!(User {
        name: form.name.trim(),
        email: form.email.trim(),
        email_verified_at: laravel::now(),
        password: &form.password,
        role,
        nip: form.nip,
        jabatan: form.jabatan,
        ttd_path,
    })
    .await?;

    Ok(Redirect::back().with("status", "Akun pengguna berhasil dibuat."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUserInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub role: String,
    pub password: Option<String>,
    pub nip: Option<String>,
    pub jabatan: Option<String>,
    #[serde(default)]
    pub remove_ttd: bool,
    #[validate(extensions("png", "jpg", "jpeg", "webp"), max_kilobytes(2048))]
    pub ttd_file: Option<UploadedFile>,
}

pub async fn update_user(
    actor: Authenticated<User>,
    mut target: User,
    Valid(form): Valid<UpdateUserInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::manage_users, ()).await?;

    let email_clean = form.email.trim().to_string();
    let conflict = User::query()
        .filter(User::email.eq(email_clean.clone()) & User::id.ne(target.id))
        .first()
        .await?
        .is_some();
    if conflict {
        return Err(laravel::Error::msg("Email sudah digunakan oleh pengguna lain."));
    }

    let role = if form.role == "admin" { Role::Admin } else { Role::Dosen };
    let next_ttd = if let Some(file) = form.ttd_file {
        Some(file.store("ttd-users").await?)
    } else if form.remove_ttd {
        None
    } else {
        target.ttd_path.clone()
    };

    let next_password = form.password.as_deref().map(str::trim).filter(|s| s.len() >= 6);

    if let Some(raw_pw) = next_password {
        let hashed = Password::from(raw_pw);
        update!(target {
            name: form.name.trim(),
            email: email_clean,
            role,
            password: &hashed,
            nip: form.nip,
            jabatan: form.jabatan,
            ttd_path: next_ttd,
        })
        .await?;
    } else {
        update!(target {
            name: form.name.trim(),
            email: email_clean,
            role,
            nip: form.nip,
            jabatan: form.jabatan,
            ttd_path: next_ttd,
        })
        .await?;
    }

    Ok(Redirect::back().with("status", "Data pengguna dan TTD berhasil diperbarui."))
}

pub async fn show_profile(user: Authenticated<User>) -> laravel::Result<Page> {
    let me = User::find_or_fail(user.id).await?;
    Ok(inertia::render("profile/Show", props! { profile => me }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfileInput {
    #[validate(required, max_length(255))]
    pub name: String,
    pub nip: Option<String>,
    pub jabatan: Option<String>,
    pub password: Option<String>,
    #[serde(default)]
    pub remove_ttd: bool,
    #[validate(extensions("png", "jpg", "jpeg", "webp"), max_kilobytes(2048))]
    pub ttd_file: Option<UploadedFile>,
}

pub async fn update_profile(
    actor: Authenticated<User>,
    Valid(form): Valid<UpdateProfileInput>,
) -> laravel::Result<Redirect> {
    let mut target = User::find_or_fail(actor.id).await?;
    let next_ttd = if let Some(file) = form.ttd_file {
        Some(file.store("ttd-users").await?)
    } else if form.remove_ttd {
        None
    } else {
        target.ttd_path.clone()
    };

    let next_password = form.password.as_deref().map(str::trim).filter(|s| s.len() >= 6);

    if let Some(raw_pw) = next_password {
        let hashed = Password::from(raw_pw);
        update!(target {
            name: form.name.trim(),
            nip: form.nip,
            jabatan: form.jabatan,
            password: &hashed,
            ttd_path: next_ttd,
        })
        .await?;
    } else {
        update!(target {
            name: form.name.trim(),
            nip: form.nip,
            jabatan: form.jabatan,
            ttd_path: next_ttd,
        })
        .await?;
    }

    Ok(Redirect::back().with("status", "Profil & TTD berhasil diperbarui dan siap dipakai di RPS."))
}

pub async fn serve_ttd(_actor: Authenticated<User>, target: User) -> laravel::Result<Response> {
    let Some(ref rel_path) = target.ttd_path else {
        return Err(laravel::Error::msg("TTD belum diunggah."));
    };
    let bytes = read_ttd_bytes(rel_path)?;
    let lower = rel_path.to_lowercase();
    let mime = if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else {
        "image/png"
    };

    Ok(Response::new(bytes).with_header("content-type", mime))
}

pub fn read_ttd_bytes(rel_path: &str) -> laravel::Result<Vec<u8>> {
    for candidate in [
        Path::new(rel_path).to_path_buf(),
        Path::new("storage/app/private").join(rel_path),
        Path::new("storage/app").join(rel_path),
    ] {
        if candidate.is_file() {
            return std::fs::read(candidate).map_err(laravel::Error::from);
        }
    }
    Err(laravel::Error::msg("File gambar TTD tidak ditemukan."))
}

pub async fn delete_user(actor: Authenticated<User>, target: User) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::manage_users, ()).await?;
    if actor.id == target.id {
        return Err(laravel::Error::msg("Tidak dapat menghapus akun yang sedang login."));
    }
    target.delete().await?;
    Ok(Redirect::back().with("status", "Akun pengguna dihapus."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveApiSettingsInput {
    pub serper_api_key: Option<String>,
    pub google_search_api_key: Option<String>,
    pub google_search_cx: Option<String>,
    pub openai_api_key: Option<String>,
    pub openai_base_url: Option<String>,
    pub openai_model: Option<String>,
}

pub async fn save_api_settings(
    user: Authenticated<User>,
    Valid(form): Valid<SaveApiSettingsInput>,
) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_users, ()).await?;

    let pairs = [
        ("serper_api_key", form.serper_api_key),
        ("google_search_api_key", form.google_search_api_key),
        ("google_search_cx", form.google_search_cx),
        ("openai_api_key", form.openai_api_key),
        ("openai_base_url", form.openai_base_url),
        ("openai_model", form.openai_model),
    ];

    for (k, v) in pairs {
        if let Some(val) = v {
            if let Some(mut existing) = AppSetting::query().filter(AppSetting::key.eq(k)).first().await? {
                update!(existing {
                    value: Some(val.trim().to_string())
                })
                .await?;
            } else {
                create!(AppSetting {
                    key: k,
                    value: Some(val.trim().to_string()),
                })
                .await?;
            }
        }
    }

    Ok(Redirect::back().with("status", "Pengaturan integrasi Google Search & AI disimpan."))
}
