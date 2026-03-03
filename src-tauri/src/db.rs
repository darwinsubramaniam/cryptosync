use std::path::PathBuf;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;
use tokio::sync::OnceCell;
use tracing::{info, instrument};

pub static DB: OnceCell<Surreal<Any>> = OnceCell::const_new();

#[instrument(skip_all, fields(path = %app_data_dir.display()))]
pub async fn init(app_data_dir: PathBuf) -> surrealdb::Result<()> {
    let db_path = app_data_dir.join("cryptosync.db");
    let url = format!("rocksdb://{}", db_path.display());

    let db = surrealdb::engine::any::connect(url).await?;
    db.use_ns("cryptosync").use_db("main").await?;

    DB.set(db).map_err(|_| {
        surrealdb::Error::connection("Database already initialized".to_string(), None)
    })?;

    info!("Database connected");
    Ok(())
}

pub fn get() -> &'static Surreal<Any> {
    DB.get().expect("database not initialized")
}
