// Analisador léxico do PinkPoke.
// Lê o código-fonte caractere por caractere e produz a lista de tokens e a tabela de símbolos.
// Espaços, tabs e quebras de linha são descartados; cada token guarda a linha onde apareceu.

pub const RESERVADAS: [&str; 17] = [
    "int", "bool", "func", "proc", "call", "exec", "if", "else", "while", "return", "stop",
    "skip", "display", "true", "false", "pink", "poke",
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Categoria {
    Id(usize), // identificador; guarda o índice na tabela de símbolos
    Num,       // número inteiro
    Reservada, // palavra reservada (int, while, pink...)
    Simbolo,   // operador ou delimitador (+, ==, (, {, ,...)
    Fim,       // fim do arquivo ($), facilita o sintático
}

#[derive(Debug, Clone)]
pub struct Token {
    pub categoria: Categoria,
    pub lexema: String,
    pub linha: usize,
}

#[derive(Debug)]
pub struct Simbolo {
    pub lexema: String,
    pub linha: usize, // linha da primeira ocorrência
}

pub fn analisar(fonte: &str) -> Result<(Vec<Token>, Vec<Simbolo>), String> {
    let chars: Vec<char> = fonte.chars().collect();
    let mut tokens = Vec::new();
    let mut tabela = Vec::new();
    let mut linha = 1;
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        let inicio = i;

        // Espaçamento: descartado (só conta as linhas)
        if c == '\n' {
            linha += 1;
            i += 1;
            continue;
        }
        if c == ' ' || c == '\t' || c == '\r' {
            i += 1;
            continue;
        }

        let categoria = if c.is_ascii_alphabetic() {
            // ID = letra (letra | digito)*
            while i < chars.len() && chars[i].is_ascii_alphanumeric() {
                i += 1;
            }
            let lexema: String = chars[inicio..i].iter().collect();
            if RESERVADAS.contains(&lexema.as_str()) {
                Categoria::Reservada
            } else {
                Categoria::Id(indice_na_tabela(&mut tabela, &lexema, linha))
            }
        } else if c.is_ascii_digit() {
            // NUM = digito+
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            // Número colado em letra (12abc): erro léxico
            if i < chars.len() && chars[i].is_ascii_alphabetic() {
                while i < chars.len() && chars[i].is_ascii_alphanumeric() {
                    i += 1;
                }
                let lexema: String = chars[inicio..i].iter().collect();
                return Err(format!("linha {linha}: número malformado '{lexema}'"));
            }
            Categoria::Num
        } else if "=!<>".contains(c) {
            // = == != < <= > >=  (maior casamento: tenta pegar o '=' seguinte)
            i += 1;
            if i < chars.len() && chars[i] == '=' {
                i += 1;
            } else if c == '!' {
                return Err(format!("linha {linha}: esperado '=' após '!'"));
            }
            Categoria::Simbolo
        } else if "+-*/(){},".contains(c) {
            i += 1;
            Categoria::Simbolo
        } else {
            return Err(format!("linha {linha}: caractere inválido '{c}'"));
        };

        let lexema = chars[inicio..i].iter().collect();
        tokens.push(Token { categoria, lexema, linha });
    }

    tokens.push(Token { categoria: Categoria::Fim, lexema: "$".to_string(), linha });
    Ok((tokens, tabela))
}

// Devolve o índice do identificador na tabela; se ainda não existe, insere.
fn indice_na_tabela(tabela: &mut Vec<Simbolo>, lexema: &str, linha: usize) -> usize {
    if let Some(indice) = tabela.iter().position(|s| s.lexema == lexema) {
        return indice;
    }
    tabela.push(Simbolo { lexema: lexema.to_string(), linha });
    tabela.len() - 1
}

#[cfg(test)]
mod testes {
    use super::*;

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
    fn erros_lexicos() {
        assert!(analisar("x = a_b").is_err());
        assert!(analisar("!x").is_err());
        assert!(analisar("x = 12abc").is_err());
    }
}
