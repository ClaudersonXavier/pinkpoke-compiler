// Analisador sintático do PinkPoke.
// Descendente recursivo (top-down), LL(1): uma função por regra da gramática (docs/01-gramatica.md),
// e cada decisão olha só o token atual. As repetições { } viram laços while, sem recursão à esquerda.
// Enquanto confere os tokens, monta a árvore sintática: cada regra vira um nó e cada token, uma folha.

use crate::lexer::{Categoria, Token};

type Resultado = Result<(), String>;

// Um nó da árvore sintática: uma regra (<Comando>) ou um token (while, x, =).
pub struct No {
    pub nome: String,
    pub filhos: Vec<No>,
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,     // índice do token atual (o lookahead)
    pilha: Vec<No>, // nós em construção; o último é o da regra que está rodando
}

pub fn analisar(tokens: &[Token]) -> Result<No, String> {
    // A pilha começa com uma raiz auxiliar, que vai receber o nó <Programa>
    let raiz = No { nome: String::new(), filhos: Vec::new() };
    let mut p = Parser { tokens, pos: 0, pilha: vec![raiz] };
    p.programa()?;
    if p.atual().categoria != Categoria::Fim {
        p.erro("esperado fim do arquivo após 'poke'")?;
    }
    let mut raiz = p.pilha.pop().unwrap();
    Ok(raiz.filhos.pop().unwrap()) // o nó <Programa>
}

impl Parser<'_> {
    // ---------- Auxiliares ----------

    fn atual(&self) -> &Token {
        &self.tokens[self.pos]
    }

    // Consome o token atual; ele vira uma folha do nó da regra que está rodando.
    fn avanca(&mut self) {
        let folha = No { nome: self.atual().lexema.clone(), filhos: Vec::new() };
        self.pilha.last_mut().unwrap().filhos.push(folha);
        self.pos += 1;
    }

    // Abre um nó para a regra, roda a regra e, se deu certo, pendura o nó no nó pai.
    fn no(&mut self, nome: &str, regra: impl FnOnce(&mut Self) -> Resultado) -> Resultado {
        self.pilha.push(No { nome: format!("<{nome}>"), filhos: Vec::new() });
        regra(self)?;
        let no = self.pilha.pop().unwrap();
        self.pilha.last_mut().unwrap().filhos.push(no);
        Ok(())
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
        self.no("Programa", |p| {
            p.declaracoes()?;
            p.bloco_principal()
        })
    }

    // <Bloco principal> ::= 'pink' <Comando> { <Comando> } 'poke'
    fn bloco_principal(&mut self) -> Resultado {
        self.no("Bloco principal", |p| {
            p.espera("pink")?;
            p.lista_de_comandos()?;
            p.espera("poke")
        })
    }

    // <Declarações> ::= { <Declarar variável> } { <Função> | <Procedimento> }
    fn declaracoes(&mut self) -> Resultado {
        self.no("Declarações", |p| {
            while p.e_um(&["int", "bool"]) {
                p.declarar_variavel()?;
            }
            while p.e_um(&["func", "proc"]) {
                p.funcao_ou_procedimento()?;
            }
            Ok(())
        })
    }

    // <Bloco> ::= '{' { <Declarar variável> } <Comando> { <Comando> } '}'
    // (só variáveis: funções e procedimentos não podem ser aninhados)
    fn bloco(&mut self) -> Resultado {
        self.no("Bloco", |p| {
            p.espera("{")?;
            while p.e_um(&["int", "bool"]) {
                p.declarar_variavel()?;
            }
            p.lista_de_comandos()?;
            p.espera("}")
        })
    }

    // <Comandos> ::= '{' <Comando> { <Comando> } '}'
    fn comandos(&mut self) -> Resultado {
        self.no("Comandos", |p| {
            p.espera("{")?;
            p.lista_de_comandos()?;
            p.espera("}")
        })
    }

    // <Comando> { <Comando> }  (trecho comum a <Bloco principal>, <Bloco> e <Comandos>; não vira nó)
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
        self.no("Declarar variável", |p| {
            p.tipo()?;
            p.espera_id()?;
            while p.e_um(&[","]) {
                p.avanca();
                p.espera_id()?;
            }
            Ok(())
        })
    }

    // <Tipo> ::= 'int' | 'bool'
    fn tipo(&mut self) -> Resultado {
        self.no("Tipo", |p| {
            if p.e_um(&["int", "bool"]) {
                p.avanca();
                Ok(())
            } else {
                p.erro("esperado tipo 'int' ou 'bool'")
            }
        })
    }

    // <Função>       ::= 'func' ID '(' [ <Parâmetros> ] ')' <Bloco>
    // <Procedimento> ::= 'proc' ID '(' [ <Parâmetros> ] ')' <Bloco>
    // As duas regras só diferem na primeira palavra, então dividem a mesma função.
    fn funcao_ou_procedimento(&mut self) -> Resultado {
        let nome = if self.e_um(&["func"]) { "Função" } else { "Procedimento" };
        self.no(nome, |p| {
            p.avanca(); // 'func' ou 'proc' (já conferido em declaracoes)
            p.espera_id()?;
            p.espera("(")?;
            if p.e_um(&["int", "bool"]) {
                p.parametros()?;
            }
            p.espera(")")?;
            p.bloco()
        })
    }

    // <Parâmetros> ::= <Tipo> ID { ',' <Tipo> ID }
    fn parametros(&mut self) -> Resultado {
        self.no("Parâmetros", |p| {
            p.tipo()?;
            p.espera_id()?;
            while p.e_um(&[","]) {
                p.avanca();
                p.tipo()?;
                p.espera_id()?;
            }
            Ok(())
        })
    }

    // ---------- Comandos ----------

    // <Comando> ::= <Atribuição> | <Chamada de procedimento> | <Desvio condicional> | <Comando de laço>
    //             | <Retorno de valor> | <Desvio incondicional de parada>
    //             | <Desvio incondicional de iteração> | <Impressão na tela> | <Comandos>
    // O token atual decide a alternativa (todos os FIRST são diferentes).
    fn comando(&mut self) -> Resultado {
        self.no("Comando", |p| {
            if p.e_id() {
                return p.atribuicao();
            }
            match p.atual().lexema.as_str() {
                "exec" => p.chamada_de_procedimento(),
                "if" => p.desvio_condicional(),
                "while" => p.comando_de_laco(),
                "return" => p.retorno_de_valor(),
                "stop" => p.palavra_sozinha("Desvio incondicional de parada"),
                "skip" => p.palavra_sozinha("Desvio incondicional de iteração"),
                "display" => p.impressao_na_tela(),
                "{" => p.comandos(),
                _ => p.erro("esperado comando"),
            }
        })
    }

    // <Atribuição> ::= ID '=' <Expressão>
    fn atribuicao(&mut self) -> Resultado {
        self.no("Atribuição", |p| {
            p.avanca(); // ID (já conferido em comando)
            p.espera("=")?;
            p.expressao()
        })
    }

    // <Chamada de procedimento> ::= 'exec' ID '(' [ <Argumentos> ] ')'
    fn chamada_de_procedimento(&mut self) -> Resultado {
        self.no("Chamada de procedimento", |p| {
            p.avanca(); // 'exec'
            p.espera_id()?;
            p.argumentos()
        })
    }

    // <Desvio condicional> ::= 'if' '(' <Expressão> ')' <Comandos> [ 'else' <Comandos> ]
    fn desvio_condicional(&mut self) -> Resultado {
        self.no("Desvio condicional", |p| {
            p.avanca(); // 'if'
            p.espera("(")?;
            p.expressao()?;
            p.espera(")")?;
            p.comandos()?;
            if p.e_um(&["else"]) {
                p.avanca();
                p.comandos()?;
            }
            Ok(())
        })
    }

    // <Comando de laço> ::= 'while' '(' <Expressão> ')' <Comandos>
    fn comando_de_laco(&mut self) -> Resultado {
        self.no("Comando de laço", |p| {
            p.avanca(); // 'while'
            p.espera("(")?;
            p.expressao()?;
            p.espera(")")?;
            p.comandos()
        })
    }

    // <Retorno de valor> ::= 'return' <Expressão>
    fn retorno_de_valor(&mut self) -> Resultado {
        self.no("Retorno de valor", |p| {
            p.avanca(); // 'return'
            p.expressao()
        })
    }

    // <Desvio incondicional de parada>   ::= 'stop'
    // <Desvio incondicional de iteração> ::= 'skip'
    fn palavra_sozinha(&mut self, nome: &str) -> Resultado {
        self.no(nome, |p| {
            p.avanca(); // 'stop' ou 'skip'
            Ok(())
        })
    }

    // <Impressão na tela> ::= 'display' '(' ( ID | NUM | 'true' | 'false' ) ')'
    fn impressao_na_tela(&mut self) -> Resultado {
        self.no("Impressão na tela", |p| {
            p.avanca(); // 'display'
            p.espera("(")?;
            if p.e_id() || p.atual().categoria == Categoria::Num || p.e_um(&["true", "false"]) {
                p.avanca();
            } else {
                return p.erro("esperado identificador, número, 'true' ou 'false'");
            }
            p.espera(")")
        })
    }

    // '(' [ <Argumentos> ] ')'   com   <Argumentos> ::= <Expressão> { ',' <Expressão> }
    fn argumentos(&mut self) -> Resultado {
        self.espera("(")?;
        if !self.e_um(&[")"]) {
            self.no("Argumentos", |p| {
                p.expressao()?;
                while p.e_um(&[","]) {
                    p.avanca();
                    p.expressao()?;
                }
                Ok(())
            })?;
        }
        self.espera(")")
    }

    // ---------- Expressões ----------

    // <Expressão> ::= <Expressão aritmética> [ <Operador relacional> <Expressão aritmética> ]
    fn expressao(&mut self) -> Resultado {
        self.no("Expressão", |p| {
            p.expressao_aritmetica()?;
            if p.e_um(&["==", "!=", ">", ">=", "<", "<="]) {
                p.avanca();
                p.expressao_aritmetica()?;
            }
            Ok(())
        })
    }

    // <Expressão aritmética> ::= [ '+' | '-' ] <Termo> { ( '+' | '-' ) <Termo> }
    fn expressao_aritmetica(&mut self) -> Resultado {
        self.no("Expressão aritmética", |p| {
            if p.e_um(&["+", "-"]) {
                p.avanca();
            }
            p.termo()?;
            while p.e_um(&["+", "-"]) {
                p.avanca();
                p.termo()?;
            }
            Ok(())
        })
    }

    // <Termo> ::= <Fator> { ( '*' | '/' ) <Fator> }
    fn termo(&mut self) -> Resultado {
        self.no("Termo", |p| {
            p.fator()?;
            while p.e_um(&["*", "/"]) {
                p.avanca();
                p.fator()?;
            }
            Ok(())
        })
    }

    // <Fator> ::= ID | NUM | <Chamada de função> | '(' <Expressão> ')' | 'true' | 'false'
    fn fator(&mut self) -> Resultado {
        self.no("Fator", |p| {
            if p.e_um(&["call"]) {
                p.chamada_de_funcao()
            } else if p.e_um(&["("]) {
                p.avanca();
                p.expressao()?;
                p.espera(")")
            } else if p.e_id() || p.atual().categoria == Categoria::Num || p.e_um(&["true", "false"]) {
                p.avanca();
                Ok(())
            } else {
                p.erro("esperado expressão")
            }
        })
    }

    // <Chamada de função> ::= 'call' ID '(' [ <Argumentos> ] ')'
    fn chamada_de_funcao(&mut self) -> Resultado {
        self.no("Chamada de função", |p| {
            p.avanca(); // 'call'
            p.espera_id()?;
            p.argumentos()
        })
    }
}
