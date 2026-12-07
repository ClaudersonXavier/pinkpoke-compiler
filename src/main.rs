mod lexer;

use lexer::Categoria;
use std::{env, fs, process};

fn main() {
    // Uso: pinkpoke [lex] arquivo.pk
    let args: Vec<String> = env::args().skip(1).collect();
    
    let (modo, caminho) = match args.as_slice() {
        [modo, caminho] => (modo.as_str(), caminho),
        [caminho] => ("tudo", caminho),
        _ => sair("uso: pinkpoke [lex] arquivo.pk"),
    };
    
    if modo != "lex" && modo != "tudo" {
        sair(&format!("modo desconhecido: {modo}"));
    }

    let fonte = fs::read_to_string(caminho)
        .unwrap_or_else(|e| sair(&format!("erro ao ler {caminho}: {e}")));

    // Passo 1: léxico
    let (tokens, tabela) = lexer::analisar(&fonte)
        .unwrap_or_else(|e| sair(&format!("Erro léxico: {e}")));

    println!("== Tokens ==");
    println!("{:<6} {:<10} {}", "linha", "categoria", "lexema");
    for t in &tokens {
        let categoria = match t.categoria {
            Categoria::Id(i) => format!("ID[{i}]"),
            Categoria::Num => "NUM".into(),
            Categoria::Reservada => "RESERVADA".into(),
            Categoria::Simbolo => "SIMBOLO".into(),
            Categoria::Fim => "FIM".into(),
        };
        println!("{:<6} {:<10} {}", t.linha, categoria, t.lexema);
    }

    println!("\n== Tabela de símbolos ==");
    println!("{:<6} {:<10} {}", "índice", "lexema", "linha");
    for (i, s) in tabela.iter().enumerate() {
        println!("{:<6} {:<10} {}", i, s.lexema, s.linha);
    }

    // Passo 2 (sintático): próximo passo
}

fn sair(msg: &str) -> ! {
    eprintln!("{msg}");
    process::exit(1);
}
