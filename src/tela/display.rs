use crate::models::cliente::Cliente;
use crate::repositorios::generico_repository;
use std::io;
use std::process::Command;
use std::thread;
use std::time::Duration;

pub fn criar_cliente() {
  limpar_tela();
  let mut nome: String = String::new();
  let mut telefone: String = String::new();

  println!("Nome do Cliente: ");
  io::stdin().read_line(&mut nome).expect("Falha ao ler o nome");
  println!("Telefone do Cliente: ");
  io::stdin().read_line(&mut telefone).expect("Falha ao ler o telefone");

  let cliente = Cliente {
    id: 0,
    nome: nome.trim().to_string(),
    telefone: telefone.trim().to_string()
  };

  generico_repository::inserir(&cliente).expect("Falha ao criar cliente");
  println!("Cadastro realizado com sucesso");
  pausar_por_segundos(2);
  limpar_tela();
}
pub fn mostrar_clientes() -> Result<(), Box<dyn std::error::Error>> {
  limpar_tela();
  let clientes = generico_repository::listar_todos::<Cliente>()?;
  for cliente in clientes {
    println!("____________________________");
    println!("ID: {}", cliente.id);
    println!("Nome: {}", cliente.nome);
    println!("Telefone: {}", cliente.telefone);
    println!("____________________________");
  }

    pausar_ate_enter();
    Ok(())
  
}
fn pausar_ate_enter() {
  println!("Pressione enter para continuar ...");
  let mut descartar: String = String::new();
  io::stdin()
     .read_line(&mut descartar)
     .expect("Falha ao ler a entrada");
  limpar_tela();
}
fn limpar_tela() {
  if cfg!(target_os = "windows") {
    Command::new("cmd")
          .arg("/C")
          .arg("cls") 
          .status()
          .unwrap();
  }
}
fn pausar_por_segundos(segundos: u64) {
  thread::sleep(Duration::from_secs(segundos));
}
pub fn atualizar_cliente() -> Result<(), Box<dyn std::error::Error>> {
  limpar_tela();
  let mut id: String = String::new();
  let mut nome: String = String::new();
  let mut telefone: String = String::new();

  println!("ID do cliente a ser atualizado: ");
  io::stdin().read_line(&mut id).expect("Falha ao ler o ID");
  let id: u32 = id
  .trim()
  .parse()
  .expect("ID invalido");

  println!(" Nome do Cliente: ");
  io::stdin().read_line(&mut nome).expect("Falha ao ler o nome");
  println!(" Novo telefone do Cliente: ");
  io::stdin().read_line(&mut telefone).expect("Falha ao ler o telefone");

   let cliente = Cliente {
    id: id,
    nome: nome.trim().to_string(),
    telefone: telefone.trim().to_string()
  };

  generico_repository::atualizar(id, &cliente).expect("Falha ao atualizar cliente");
  println!("Cliente atualizado com sucesso.");

  pausar_por_segundos(2);
  limpar_tela();
  Ok(())
}
pub fn excluir_cliente() -> Result<(), Box<dyn std::error::Error>> {
  limpar_tela();
  let mut id: String = String::new();

  println!("ID do cliente a ser excluido: ");
  io::stdin().read_line(&mut id).expect("Falha ao ler o ID");
  let id: u32 = id.trim().parse::<u32>().expect("ID invalido");

  generico_repository::excluir::<Cliente>(id).expect("Falha ao excluir cliente");

  println!("Cliente excluido com sucesso");
  pausar_por_segundos(2);
  limpar_tela();
  Ok(())
}