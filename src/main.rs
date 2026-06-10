#[macro_use]
extern crate model_macro;
mod config;
mod models;
mod tela;
mod repositorios;
use tela_display;
use repositorios::generico_repository;
use models::cliente::Cliente;

fn main() {
    generico_repository::apagar_tabela::<Cliente>();

    generico_repository::criar_tabela::<Cliente>().expect("falha ao criar tabela");

   loop {
    println!("CRUD Clientes");
    println!("1. Criar Cliente");
    println!("2. Listar Clientes");
    println!("3. Atualizar Clientes");
    println!("4. Excluir Clientes");
    println!("Sair");
   } 

  let clientes =
    generico_repository::listar_todos::<Cliente>().unwrap();

    println!("Clientes encontrados: {}", clientes.len());

    for cliente in clientes {
        println!("ID: {}", cliente.id);
        println!("Nome: {}", cliente.nome);
        println!("Telefone: {}", cliente.telefone);
        println!("--------------------");
    }
}