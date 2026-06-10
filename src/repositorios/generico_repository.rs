use mysql::prelude::*;
use mysql::params;

use std::collections::HashMap;

use crate::config::cnn::obter_conexao;
use model_macro::traits::sql::Generatable;

/// Cria a tabela correspondente ao tipo T.
pub fn criar_tabela<T: Generatable>() -> Result<(), mysql::Error> {
    let mut conn = obter_conexao()?;

    let sql = T::generate_sql_create_table();

    conn.exec_drop(&sql, ())?;

    Ok(())
}

/// Remove a tabela correspondente ao tipo T.
pub fn apagar_tabela<T: Generatable>() -> Result<(), mysql::Error> {
    let mut conn = obter_conexao()?;

    let sql = T::generate_sql_drop_table();

    conn.exec_drop(&sql, ())?;

    Ok(())
}

pub fn inserir<T: Generatable>(
    entidade: &T,
) -> Result<(), mysql::Error> {
    let sql = T::generate_sql_insert();

    println!("SQL: {}", sql);
    println!("Params: {:?}", entidade.to_params());

    Ok(())
}

pub fn atualizar<T: Generatable>(
    id: u32,
    entidade: &T,
) -> Result<(), mysql::Error> {
    let sql = T::generate_sql_update();

    println!("SQL: {}", sql);
    println!("ID: {}", id);
    println!("Params: {:?}", entidade.to_params());

    Ok(())
}

/// Exclui uma entidade pelo ID.
pub fn excluir<T: Generatable>(
    id: u32,
) -> Result<(), mysql::Error> {
    let mut conn = obter_conexao()?;

    let sql = T::generate_sql_delete();

    conn.exec_drop(
        &sql,
        params! {
            "id" => id,
        },
    )?;

    Ok(())
}

/// Lista todos os registros da tabela correspondente.
pub fn listar_todos<T: Generatable>()
    -> Result<Vec<T>, mysql::Error>
{
    let mut conn = obter_conexao()?;

    let sql = T::generate_sql_select();

    let rows: Vec<mysql::Row> = conn.query(sql)?;

    let mut entities = Vec::new();

    for row in rows {
        let mut raw_data = HashMap::new();

        let columns = row.columns_ref();

        for (index, column) in columns.iter().enumerate() {
            let key = column.name_str().to_string();

            let value = row
                .get::<String, usize>(index)
                .unwrap_or_default();

            raw_data.insert(key, value);
        }

        entities.push(
            T::from_raw(&raw_data)
        );
    }

    Ok(entities)
}