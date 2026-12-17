use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("watched_repositories", |table| {
            table.id();
            table.string("slug").unique();
            table.timestamps();
        })
        .await
}
