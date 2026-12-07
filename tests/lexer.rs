// Testes do analisador léxico. Rodar com: cargo test

use pinkpoke::lexer::analisar;

// Só os lexemas, para comparar fácil.
fn lexemas(fonte: &str) -> Vec<String> {
    analisar(fonte).unwrap().0.into_iter().map(|t| t.lexema).collect()
}

#[test]
fn maior_casamento() {
    assert_eq!(lexemas("a>=b == c"), ["a", ">=", "b", "==", "c", "$"]);
    assert_eq!(lexemas("intx int x"), ["intx", "int", "x", "$"]);
}

#[test]
fn tabela_sem_repeticao() {
    let (tokens, tabela) = analisar("x = x + y").unwrap();
    assert_eq!(tabela.len(), 2);
    assert_eq!(tokens[0].categoria, tokens[2].categoria); // os dois "x" apontam para o mesmo símbolo
}

#[test]
fn linha_de_cada_token() {
    let (tokens, _) = analisar("int x\n\npink").unwrap();
    let linhas: Vec<usize> = tokens.iter().map(|t| t.linha).collect();
    assert_eq!(linhas, [1, 1, 3, 3]); // int, x, pink, $
}

#[test]
fn erros_lexicos() {
    assert!(analisar("x = a_b").is_err()); // caractere inválido
    assert!(analisar("!x").is_err()); // '!' sem '='
    assert!(analisar("x = 12abc").is_err()); // número malformado
}
