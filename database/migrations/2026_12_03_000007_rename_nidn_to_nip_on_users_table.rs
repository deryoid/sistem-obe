use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE users RENAME COLUMN nidn TO nip")
        .statement()
        .await?;
    Ok(())
}
