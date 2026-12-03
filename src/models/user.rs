use laravel::auth::{Access, Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Admin,
    Dosen,
}

#[model(table = "users")]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub role: Role,
    pub nip: Option<String>,
    pub jabatan: Option<String>,
    pub ttd_path: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn manage_curriculum(user: &User) -> Access {
        if user.role == Role::Admin {
            Access::allow()
        } else {
            Access::deny("Hanya Admin yang dapat mengubah struktur kurikulum OBE.")
        }
    }

    pub fn manage_users(user: &User) -> Access {
        if user.role == Role::Admin {
            Access::allow()
        } else {
            Access::deny("Hanya Admin yang dapat mengelola akun pengguna.")
        }
    }

    pub fn manage_templates(user: &User) -> Access {
        if matches!(user.role, Role::Admin | Role::Dosen) {
            Access::allow()
        } else {
            Access::deny("Akses template ditolak.")
        }
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            role: Role::Dosen,
            nip: None::<String>,
            jabatan: Some("Dosen".to_string()),
            ttd_path: None::<String>,
        })
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| {
            user.role(Role::Admin)
                .jabatan(Some("Koordinator Program Studi".to_string()))
        })
    }

    pub fn dosen(self) -> Self {
        self.state(|user, _| user.role(Role::Dosen).jabatan(Some("Dosen".to_string())))
    }
}
