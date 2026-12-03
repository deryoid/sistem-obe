use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("rps_templates", |table| {
            table.string("semester_type").default("umum");
        })
        .await?;

    tx.schema()
        .alter("rps_documents", |table| {
            table.text("penyusun_rps").nullable();
            table.string("tahun_cover").nullable();
        })
        .await
}
