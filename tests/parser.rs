// Testes do analisador sintático. Rodar com: cargo test

use pinkpoke::parser::No;
use pinkpoke::{lexer, parser};

// Passa o texto pelo léxico e depois pelo sintático.
fn aceita(fonte: &str) -> bool {
    parser::analisar(&lexer::analisar(fonte).unwrap().0).is_ok()
}

// Junta as folhas da árvore (os tokens), da esquerda para a direita.
// Nós de regra têm a forma <Nome>; um nó de regra pode ficar sem filhos (ex.: <Declarações> vazia).
// O tamanho > 2 evita confundir os operadores '<' e '<=' com regras.
fn folhas(no: &No, saida: &mut Vec<String>) {
    let e_regra = no.nome.len() > 2 && no.nome.starts_with('<') && no.nome.ends_with('>');
    if no.filhos.is_empty() && !e_regra {
        saida.push(no.nome.clone());
    }
    for filho in &no.filhos {
        folhas(filho, saida);
    }
}

#[test]
fn exemplo_do_pdf() {
    assert!(aceita(include_str!("../exemplos/exemplo.pk")));
}

#[test]
fn arvore_sintatica() {
    let fonte = include_str!("../exemplos/exemplo.pk");
    let tokens = lexer::analisar(fonte).unwrap().0;
    let arvore = parser::analisar(&tokens).unwrap();
    assert_eq!(arvore.nome, "<Programa>");

    // Lidas da esquerda para a direita, as folhas são exatamente os tokens do programa (sem o $)
    let mut lidas = Vec::new();
    folhas(&arvore, &mut lidas);
    let esperadas: Vec<String> = tokens[..tokens.len() - 1].iter().map(|t| t.lexema.clone()).collect();
    assert_eq!(lidas, esperadas);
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
