// Testes do analisador sintático. Rodar com: cargo test

use pinkpoke::{lexer, parser};

// Passa o texto pelo léxico e depois pelo sintático.
fn aceita(fonte: &str) -> bool {
    parser::analisar(&lexer::analisar(fonte).unwrap().0).is_ok()
}

#[test]
fn exemplo_do_pdf() {
    assert!(aceita(include_str!("../exemplos/exemplo.pk")));
}

#[test]
fn construcoes_validas() {
    assert!(aceita("pink while (x < 1) { x = x + 1 } poke"));
    assert!(aceita("pink if (a) { stop } else { skip } poke"));
    assert!(aceita("pink x = -a * (b + call f()) poke"));
    assert!(aceita("pink return a * 2 poke")); // return aceita expressão
}

#[test]
fn construcoes_invalidas() {
    assert!(!aceita("pink x = 1")); // falta 'poke'
    assert!(!aceita("pink if (a) x = 1 poke")); // if exige { }
    assert!(!aceita("pink while (a) x = 1 poke")); // while exige { }
    assert!(!aceita("func f() { func g() { stop } stop } pink stop poke")); // sem aninhamento
    assert!(!aceita("pink display(x + 1) poke")); // display só valor simples
    assert!(!aceita("pink x = a < b < c poke")); // um relacional só
    assert!(!aceita("pink call f() poke")); // call não é comando
    assert!(!aceita("pink poke")); // bloco principal precisa de 1 comando
}
