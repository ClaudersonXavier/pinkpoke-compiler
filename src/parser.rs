// Analisador sintático do PinkPoke.
// Descendente recursivo (top-down), LL(1): uma função por regra da gramática (docs/01-gramatica.md),
// e cada decisão olha só o token atual. As repetições { } viram laços while, sem recursão à esquerda.

use crate::lexer::{Categoria, Token};

type Resultado = Result<(), String>;

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize, // índice do token atual (o lookahead)
}

pub fn analisar(tokens: &[Token]) -> Resultado {
    let mut p = Parser { tokens, pos: 0 };
    p.programa()?;
    if p.atual().categoria != Categoria::Fim {
        return p.erro("esperado fim do arquivo após 'poke'");
    }
    Ok(())
}

impl Parser<'_> {
    // ---------- Auxiliares ----------

    fn atual(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn avanca(&mut self) {
        self.pos += 1;
    }

    // O token atual é um destes lexemas?
    fn e_um(&self, lexemas: &[&str]) -> bool {
        lexemas.contains(&self.atual().lexema.as_str())
    }

    fn e_id(&self) -> bool {
        matches!(self.atual().categoria, Categoria::Id(_))
    }

    // Consome o token se for o esperado; senão, erro.
    fn espera(&mut self, lexema: &str) -> Resultado {
        if self.e_um(&[lexema]) {
            self.avanca();
            Ok(())
        } else {
            self.erro(&format!("esperado '{lexema}'"))
        }
    }

    fn espera_id(&mut self) -> Resultado {
        if self.e_id() {
            self.avanca();
            Ok(())
        } else {
            self.erro("esperado identificador")
        }
    }

    fn erro(&self, msg: &str) -> Resultado {
        let t = self.atual();
        Err(format!("linha {}: {msg}, encontrado '{}'", t.linha, t.lexema))
    }

    // ---------- Estrutura do programa ----------

    // <Programa> ::= <Declarações> <Bloco principal>
    fn programa(&mut self) -> Resultado {
        self.declaracoes()?;
        self.bloco_principal()
    }

    // <Bloco principal> ::= 'pink' <Comando> { <Comando> } 'poke'
    fn bloco_principal(&mut self) -> Resultado {
        self.espera("pink")?;
        self.lista_de_comandos()?;
        self.espera("poke")
    }

    // <Declarações> ::= { <Declarar variável> } { <Função> | <Procedimento> }
    fn declaracoes(&mut self) -> Resultado {
        while self.e_um(&["int", "bool"]) {
            self.declarar_variavel()?;
        }
        while self.e_um(&["func", "proc"]) {
            self.funcao_ou_procedimento()?;
        }
        Ok(())
    }

    // <Bloco> ::= '{' { <Declarar variável> } <Comando> { <Comando> } '}'
    // (só variáveis: funções e procedimentos não podem ser aninhados)
    fn bloco(&mut self) -> Resultado {
        self.espera("{")?;
        while self.e_um(&["int", "bool"]) {
            self.declarar_variavel()?;
        }
        self.lista_de_comandos()?;
        self.espera("}")
    }

    // <Comandos> ::= '{' <Comando> { <Comando> } '}'
    fn comandos(&mut self) -> Resultado {
        self.espera("{")?;
        self.lista_de_comandos()?;
        self.espera("}")
    }

    // <Comando> { <Comando> }  (trecho comum a <Bloco principal>, <Bloco> e <Comandos>)
    fn lista_de_comandos(&mut self) -> Resultado {
        self.comando()?;
        while self.inicia_comando() {
            self.comando()?;
        }
        Ok(())
    }

    // FIRST(<Comando>) = ID exec if while return stop skip display {
    fn inicia_comando(&self) -> bool {
        self.e_id() || self.e_um(&["exec", "if", "while", "return", "stop", "skip", "display", "{"])
    }

    // ---------- Declarações ----------

    // <Declarar variável> ::= <Tipo> ID { ',' ID }
    fn declarar_variavel(&mut self) -> Resultado {
        self.tipo()?;
        self.espera_id()?;
        while self.e_um(&[","]) {
            self.avanca();
            self.espera_id()?;
        }
        Ok(())
    }

    // <Tipo> ::= 'int' | 'bool'
    fn tipo(&mut self) -> Resultado {
        if self.e_um(&["int", "bool"]) {
            self.avanca();
            Ok(())
        } else {
            self.erro("esperado tipo 'int' ou 'bool'")
        }
    }

    // <Função>      ::= 'func' ID '(' [ <Parâmetros> ] ')' <Bloco>
    // <Procedimento> ::= 'proc' ID '(' [ <Parâmetros> ] ')' <Bloco>
    // As duas regras só diferem na primeira palavra, então dividem a mesma função.
    fn funcao_ou_procedimento(&mut self) -> Resultado {
        self.avanca(); // 'func' ou 'proc' (já conferido em declaracoes)
        self.espera_id()?;
        self.espera("(")?;
        if self.e_um(&["int", "bool"]) {
            self.parametros()?;
        }
        self.espera(")")?;
        self.bloco()
    }

    // <Parâmetros> ::= <Tipo> ID { ',' <Tipo> ID }
    fn parametros(&mut self) -> Resultado {
        self.tipo()?;
        self.espera_id()?;
        while self.e_um(&[","]) {
            self.avanca();
            self.tipo()?;
            self.espera_id()?;
        }
        Ok(())
    }

    // ---------- Comandos ----------

    // <Comando> ::= <Atribuição> | <Chamada de procedimento> | <Desvio condicional> | <Comando de laço>
    //             | <Retorno de valor> | <Desvio incondicional de parada>
    //             | <Desvio incondicional de iteração> | <Impressão na tela> | <Comandos>
    // O token atual decide a alternativa (todos os FIRST são diferentes).
    fn comando(&mut self) -> Resultado {
        if self.e_id() {
            // <Atribuição> ::= ID '=' <Expressão>
            self.avanca();
            self.espera("=")?;
            return self.expressao();
        }
        match self.atual().lexema.as_str() {
            // <Chamada de procedimento> ::= 'exec' ID '(' [ <Argumentos> ] ')'
            "exec" => {
                self.avanca();
                self.espera_id()?;
                self.argumentos()
            }
            // <Desvio condicional> ::= 'if' '(' <Expressão> ')' <Comandos> [ 'else' <Comandos> ]
            "if" => {
                self.avanca();
                self.espera("(")?;
                self.expressao()?;
                self.espera(")")?;
                self.comandos()?;
                if self.e_um(&["else"]) {
                    self.avanca();
                    self.comandos()?;
                }
                Ok(())
            }
            // <Comando de laço> ::= 'while' '(' <Expressão> ')' <Comandos>
            "while" => {
                self.avanca();
                self.espera("(")?;
                self.expressao()?;
                self.espera(")")?;
                self.comandos()
            }
            // <Retorno de valor> ::= 'return' <Expressão>
            "return" => {
                self.avanca();
                self.expressao()
            }
            // <Desvio incondicional de parada> ::= 'stop'
            // <Desvio incondicional de iteração> ::= 'skip'
            "stop" | "skip" => {
                self.avanca();
                Ok(())
            }
            // <Impressão na tela> ::= 'display' '(' ( ID | NUM | 'true' | 'false' ) ')'
            "display" => {
                self.avanca();
                self.espera("(")?;
                self.valor_simples()?;
                self.espera(")")
            }
            // <Comandos>
            "{" => self.comandos(),
            _ => self.erro("esperado comando"),
        }
    }

    // ID | NUM | 'true' | 'false'  (usado pelo display)
    fn valor_simples(&mut self) -> Resultado {
        if self.e_id() || self.atual().categoria == Categoria::Num || self.e_um(&["true", "false"]) {
            self.avanca();
            Ok(())
        } else {
            self.erro("esperado identificador, número, 'true' ou 'false'")
        }
    }

    // '(' [ <Argumentos> ] ')'   com   <Argumentos> ::= <Expressão> { ',' <Expressão> }
    fn argumentos(&mut self) -> Resultado {
        self.espera("(")?;
        if !self.e_um(&[")"]) {
            self.expressao()?;
            while self.e_um(&[","]) {
                self.avanca();
                self.expressao()?;
            }
        }
        self.espera(")")
    }

    // ---------- Expressões ----------

    // <Expressão> ::= <Expressão aritmética> [ <Operador relacional> <Expressão aritmética> ]
    fn expressao(&mut self) -> Resultado {
        self.expressao_aritmetica()?;
        if self.e_um(&["==", "!=", ">", ">=", "<", "<="]) {
            self.avanca();
            self.expressao_aritmetica()?;
        }
        Ok(())
    }

    // <Expressão aritmética> ::= [ '+' | '-' ] <Termo> { ( '+' | '-' ) <Termo> }
    fn expressao_aritmetica(&mut self) -> Resultado {
        if self.e_um(&["+", "-"]) {
            self.avanca();
        }
        self.termo()?;
        while self.e_um(&["+", "-"]) {
            self.avanca();
            self.termo()?;
        }
        Ok(())
    }

    // <Termo> ::= <Fator> { ( '*' | '/' ) <Fator> }
    fn termo(&mut self) -> Resultado {
        self.fator()?;
        while self.e_um(&["*", "/"]) {
            self.avanca();
            self.fator()?;
        }
        Ok(())
    }

    // <Fator> ::= ID | NUM | <Chamada de função> | '(' <Expressão> ')' | 'true' | 'false'
    fn fator(&mut self) -> Resultado {
        if self.e_um(&["call"]) {
            // <Chamada de função> ::= 'call' ID '(' [ <Argumentos> ] ')'
            self.avanca();
            self.espera_id()?;
            self.argumentos()
        } else if self.e_um(&["("]) {
            self.avanca();
            self.expressao()?;
            self.espera(")")
        } else if self.e_id() || self.atual().categoria == Categoria::Num || self.e_um(&["true", "false"]) {
            self.avanca();
            Ok(())
        } else {
            self.erro("esperado expressão")
        }
    }
}

#[cfg(test)]
mod testes {
    use crate::lexer;

    fn aceita(fonte: &str) -> bool {
        super::analisar(&lexer::analisar(fonte).unwrap().0).is_ok()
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
}
