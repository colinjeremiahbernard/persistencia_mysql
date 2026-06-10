use dotenvy::dotenv;
use mysql::{Opts, Pool, PooledConn};
use std::env;

pub fn obter_conexao() -> Result<PooledConn, mysql::Error> {
    dotenv().ok();

    let database_url =
        env::var("DATABASE_URL").expect("DATABASE_URL not found");

    let opts = Opts::from_url(&database_url)?;
    let pool = Pool::new(opts)?;
    let conn = pool.get_conn()?;

    Ok(conn)
}