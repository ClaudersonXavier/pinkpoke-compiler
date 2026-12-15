<div align="center">

<p align="center">
  <img src="./assets/img-header.jpeg" alt="Banner PinkPoke" width="100%">
</p>

# PinkPoke

**Compilador acadêmico com análise léxica e sintática da linguagem PinkPoke.**

[![Linguagem](https://img.shields.io/badge/linguagem-Rust-E91E63?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Cargo](https://img.shields.io/badge/build-Cargo-FF4DA6?style=for-the-badge&logo=rust&logoColor=white)](https://doc.rust-lang.org/cargo/)
[![Edição](https://img.shields.io/badge/edition-2024-E91E63?style=for-the-badge)](https://doc.rust-lang.org/edition-guide/)
[![Etapas](https://img.shields.io/badge/etapas-l%C3%A9xica%20%2B%20sint%C3%A1tica-FF4DA6?style=for-the-badge)](#arquitetura-e-fases)

**[Início rápido](#início-rápido) · [Sobre](#sobre-o-projeto) · [Arquitetura](#arquitetura-e-fases) · [Linguagem](#especificação-da-linguagem) · [Repositório](#estrutura-do-repositório) · [Instalação e uso](#como-instalar-e-executar) · [Créditos](#créditos-acadêmicos)**

</div>

## Início Rápido

Pré-requisito: Rust 1.85.0 ou superior, com Cargo instalado.

```console
git clone https://github.com/alinesors/pinkpoke-compiler.git
cd pinkpoke-compiler
cargo run -- exemplos/exemplo.pk
cargo test
```

O PinkPoke implementa análise léxica e sintática. **Não faz análise semântica, não gera código e não executa os programas-fonte.**

## Sobre o Projeto

O **PinkPoke** é um projeto desenvolvido na disciplina de **Compiladores**, sob orientação da Prof.ª Maria Aparecida Amorim Sibaldo de Carvalho. O repositório contém um compilador escrito em Rust para analisar programas da linguagem PinkPoke.

Atualmente, a implementação reconhece declarações de variáveis, funções e procedimentos, comandos de controle e expressões aritméticas e relacionais. O programa lê um arquivo `.pk` e pode exibir os tokens e a tabela de símbolos, verificar a estrutura sintática ou fazer as duas etapas. **Não há análise semântica, geração de código ou execução do programa-fonte implementadas**: a saída é um relatório textual de análise ou uma mensagem de erro.

## Arquitetura e Fases

O fluxo implementado é direto: a análise sintática recebe em memória os tokens produzidos pelo léxico.

```mermaid
flowchart LR
    A["Arquivo .pk"] --> B["Análise léxica<br/>src/lexer.rs"]
    B --> C["Tokens + tabela de símbolos"]
    C --> D["Análise sintática<br/>src/parser.rs"]
    D --> E["Relatório no terminal<br/>src/main.rs"]
    B -. "erro léxico" .-> F["Mensagem de erro"]
    D -. "erro sintático" .-> F
```

| Fase | Implementação | Responsabilidade |
|---|---|---|
| Análise léxica | [`src/lexer.rs`](./src/lexer.rs) | Percorre os caracteres, identifica palavras reservadas, identificadores, números e símbolos; registra linhas, mantém a tabela de símbolos e aponta caracteres e números malformados. |
| Análise sintática | [`src/parser.rs`](./src/parser.rs) | Valida a estrutura do programa com um parser descendente recursivo, usando o token atual como lookahead. |
| Interface de linha de comando | [`src/main.rs`](./src/main.rs) | Lê argumentos e arquivo, seleciona o modo, exibe tokens/tabela e apresenta erros ou o resultado sintático. |
| Módulos da biblioteca | [`src/lib.rs`](./src/lib.rs) | Expõe os módulos léxico e sintático para o executável e os testes. |

### Escopo atual

O parser verifica a forma sintática, mas não valida, por exemplo, se uma variável foi declarada, se os tipos são compatíveis ou se uma função retorna um valor apropriado. Análise semântica, geração de código e execução do programa-fonte não estão implementadas.

## Especificação da Linguagem

### Elementos reconhecidos

| Categoria | Elementos |
|---|---|
| Tipos | `int`, `bool` |
| Literais | Inteiros (`0`, `42`), `true`, `false` |
| Palavras reservadas | `int`, `bool`, `func`, `proc`, `call`, `exec`, `if`, `else`, `while`, `return`, `stop`, `skip`, `display`, `true`, `false`, `pink`, `poke` |
| Operadores | Atribuição `=`, aritméticos `+`, `-`, `*`, `/`, relacionais `==`, `!=`, `<`, `<=`, `>`, `>=` |
| Delimitadores | Parênteses `(` `)`, chaves `{` `}`, vírgula `,` |
| Identificadores | Começam com letra ASCII e podem continuar com letras ASCII ou dígitos; não aceitam `_`. |

O lexer não define ponto e vírgula como delimitador. Espaços, tabulações e quebras de linha separam os tokens; as quebras de linha são preservadas como número de linha no relatório.

### Estruturas sintáticas

- **Programa:** declarações de variáveis (`int` ou `bool`), depois declarações de funções/procedimentos e, por fim, o bloco principal delimitado por `pink` e `poke`.
- **Funções e procedimentos:** `func` e `proc` seguidos por identificador, parâmetros opcionais tipados entre parênteses e um bloco entre chaves. A gramática não especifica tipo de retorno.
- **Comandos:** atribuição, chamada de procedimento com `exec`, condicionais `if`/`else`, laço `while`, `return`, `stop`, `skip`, `display` e blocos.
- **Chamadas:** `call` é reconhecido como fator de expressão; `exec` é o comando para chamada de procedimento.
- **Expressões:** operandos podem ser identificadores, inteiros, booleanos, chamadas de função e expressões entre parênteses. A gramática implementa precedência de `*` e `/` sobre `+` e `-` e permite no máximo um operador relacional por expressão.
- **Blocos de controle:** `if` e `while` exigem comandos entre chaves. Blocos aceitam declarações locais de variáveis antes dos comandos; funções e procedimentos não podem ser aninhados.
- **Exibição:** `display(...)` aceita somente um identificador, número inteiro ou literal booleano — não uma expressão composta.

### Exemplo mínimo

```text
pink
   while (x < 1) { x = x + 1 }
poke
```

Este exemplo de estrutura de controle é coberto pelos testes sintáticos. O programa completo, com declarações, função, procedimento, chamadas e condicionais, está em [`exemplos/exemplo.pk`](./exemplos/exemplo.pk).

Trecho final da saída ao analisar o exemplo completo:

```text
Análise sintática: programa aceito
```

No modo padrão, a mensagem de aceitação aparece após a listagem de tokens e a tabela de símbolos. O programa-fonte não é executado.

## Estrutura do Repositório

```text
pinkpoke-compiler/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── assets/
│   └── img-header.jpeg
├── exemplos/
│   └── exemplo.pk
├── src/
│   ├── lib.rs
│   ├── lexer.rs
│   ├── main.rs
│   └── parser.rs
└── tests/
    ├── lexer.rs
    └── parser.rs
```

| Caminho | Papel |
|---|---|
| `Cargo.toml` / `Cargo.lock` | Manifesto do pacote Rust e arquivo de lock das dependências. |
| `src/lexer.rs` | Tokens, categorias, palavras reservadas e análise léxica. |
| `src/parser.rs` | Análise sintática e regras da gramática implementadas. |
| `src/main.rs` | Executável de linha de comando. |
| `src/lib.rs` | Exportação dos módulos para testes e executável. |
| `tests/lexer.rs` | Testes de tokens, tabela de símbolos, linhas e erros léxicos. |
| `tests/parser.rs` | Testes de construções sintáticas válidas e inválidas, incluindo o exemplo. |
| `exemplos/exemplo.pk` | Programa de demonstração da linguagem. |

## Como Instalar e Executar

### Pré-requisitos

- **Rust 1.85.0 ou superior**, com suporte à edição 2024.
- **Cargo**, incluído na instalação padrão do Rust.
- O projeto não declara dependências externas no `Cargo.toml`.

Instale o toolchain pelo [site oficial do Rust](https://www.rust-lang.org/tools/install) e confira as versões:

```console
rustc --version
cargo --version
```

### Compilar

```console
cargo build
```

Para gerar uma compilação otimizada:

```console
cargo build --release
```

### Executar

O executável aceita os modos opcionais abaixo:

| Comando | Resultado |
|---|---|
| `cargo run -- exemplos/exemplo.pk` | Modo padrão (`tudo`): exibe tokens e tabela e executa a análise sintática. |
| `cargo run -- lex exemplos/exemplo.pk` | Apenas análise léxica: exibe tokens e tabela de símbolos. |
| `cargo run -- parse exemplos/exemplo.pk` | Executa a análise sintática sem imprimir tokens ou tabela. |

A forma da CLI é `pinkpoke [lex|parse|tudo] arquivo.pk`. O modo também pode ser omitido (`pinkpoke arquivo.pk`), e nesse caso usa-se `tudo`. Erros de uso, leitura, léxicos ou sintáticos são enviados ao terminal e encerram o processo com código de saída diferente de zero.

### Testes

Execute todos os testes automatizados com:

```console
cargo test
```

## Créditos Acadêmicos

| Informação | Detalhe |
|---|---|
| Projeto / repositório | `pinkpoke-compiler` - Compilador PinkPoke |
| Disciplina | Compiladores |
| Orientadora | Prof.ª Maria Aparecida Amorim Sibaldo de Carvalho |
| Alunos | Aline Fernanda Soares Silva & Clauderson Branco Xavier |

