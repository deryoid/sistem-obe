mod trkj;

use laravel::db::seeder;

pub use trkj::trkj;

/// Seed the application's database with Politala D4 TRKJ OBE curriculum and RPS samples.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    trkj().await
}
