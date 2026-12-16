<div align="center">

<img src="./docs/banner.png" alt="PinkPoke Compiler Banner" width="100%" />

<h1>
  <img src="./docs/icons/love-ball.png" width="32" align="absmiddle" alt="Love Ball" />
  PinkPoke Compiler
  <img src="./docs/icons/love-ball.png" width="32" align="absmiddle" alt="Love Ball" />
</h1>

<p>Uma jornada prática pelas primeiras fases de um compilador, escrita em Rust.</p>

<p>
  <img src="https://img.shields.io/badge/Tipo-Fairy%20%2F%20Compiler-9C27B0?style=for-the-badge" alt="Tipo temático Fairy / Compiler" />
  <img src="https://img.shields.io/badge/Status-Lv.%20100-FF69B4?style=for-the-badge" alt="Status temático nível 100" />
  <img src="https://img.shields.io/badge/Rust-Edition%202024-E91E63?style=for-the-badge&logo=rust&logoColor=white" alt="Rust edição 2024" />
  <img src="https://img.shields.io/badge/Build-Cargo-9C27B0?style=for-the-badge&logo=rust&logoColor=white" alt="Build com Cargo" />
  <img src="https://img.shields.io/badge/Fases-Lexer%20%2B%20Parser-FF69B4?style=for-the-badge" alt="Análise léxica e sintática" />
</p>

<p>
  <a href="#pokedex"><img src="./docs/icons/eevee-starter.png" width="28" align="absmiddle" alt="" /> Sobre</a> |
  <a href="#arquitetura"><img src="./docs/icons/jigglypuff.png" width="25" align="absmiddle" alt="" /> Arquitetura / Pipeline</a> |
  <a href="#moveset"><img src="./docs/icons/tm-fairy.png" width="28" align="absmiddle" alt="" /> Moveset / Linguagem</a> |
  <a href="#estrutura"><img src="./docs/icons/town-map.png" width="28" align="absmiddle" alt="" /> Estrutura</a> |
  <a href="#executar"><img src="./docs/icons/hyper-potion.png" width="28" align="absmiddle" alt="" /> Como Rodar</a> |
  <a href="#equipe"><img src="./docs/icons/destiny-knot.png" width="28" align="absmiddle" alt="" /> Treinadores</a>
</p>

</div>

<a id="pokedex"></a>

<h2><img src="./docs/icons/eevee-starter.png" width="28" align="absmiddle" alt="" /> Sobre o Projeto</h2>

| Registro | Dados |
|---|---|
| Projeto | **PinkPoke Compiler** |
| Repositório | `pinkpoke-compiler` |
| Categoria | Compilador acadêmico |
| Disciplina | Compiladores |
| Orientadora | Prof.ª Maria Aparecida Amorim Sibaldo de Carvalho |
| Linguagem de implementação | Rust, edição 2024 |
| Entrada | Arquivo de texto `.pk` na linguagem PinkPoke |
| Fases implementadas | Análise léxica e análise sintática |
| Saída | Listagem de tokens e tabela de símbolos, ou resultado da validação sintática |

O PinkPoke Compiler é um projeto acadêmico para praticar conceitos de compiladores. Ele lê
um arquivo `.pk`, converte os caracteres em tokens e verifica se a sequência respeita a
gramática implementada.

O programa não executa os fontes PinkPoke. Também não possui análise semântica, geração de
código, interpretador ou árvore sintática produzida pelo parser atual. Um resultado de
"programa aceito" confirma somente que a estrutura léxica e sintática passou pelas etapas
implementadas.

<details>
<summary>O que o compilador devolve?</summary>

- No modo `lex`, imprime tokens com categoria, lexema e linha, além da tabela de símbolos.
- No modo `parse`, executa o lexer e o parser, mas imprime somente aceitação ou erro
  sintático.
- No modo padrão, imprime tokens, tabela de símbolos e o resultado sintático.
- Erros léxicos ou sintáticos encerram a execução com código diferente de zero.

</details>

<a id="arquitetura"></a>

<h2><img src="./docs/icons/jigglypuff.png" width="25" align="absmiddle" alt="" /> Jornada pelos Ginásios (Arquitetura e Fases)</h2>

O pipeline implementado tem duas etapas. As fases semântica e de geração ou execução são
apresentadas abaixo como etapas futuras, não como funcionalidades disponíveis.

```mermaid
flowchart LR
    A["Arquivo .pk"] --> B["CLI lê o arquivo<br/>src/main.rs"]
    B --> C["Insígnia do Token<br/>Análise léxica"]
    C --> D["Tokens e tabela<br/>de símbolos"]
    D --> E["Insígnia Sintática<br/>Análise sintática"]
    E --> F["Relatório no terminal<br/>aceito ou erro"]
    C -. "erro léxico" .-> G["Mensagem de erro"]
    E -. "erro sintático" .-> G
    F -. "fase futura" .-> H["Análise semântica"]
    H -. "fase futura" .-> I["Geração de código ou execução"]
```

| Fase / módulo | Arquivos | Responsabilidade real |
|---|---|---|
| Interface de linha de comando | [`src/main.rs`](./src/main.rs) | Lê os argumentos e o arquivo; seleciona `lex`, `parse` ou `tudo`; imprime as saídas e mensagens de erro. |
| Análise léxica | [`src/lexer.rs`](./src/lexer.rs) | Reconhece identificadores, números, palavras reservadas, operadores e delimitadores; registra linhas e tabela de símbolos. |
| Análise sintática | [`src/parser.rs`](./src/parser.rs) | Valida a gramática por descida recursiva LL(1), usando o token atual como lookahead. |
| Módulos públicos | [`src/lib.rs`](./src/lib.rs) | Expõe `lexer` e `parser` ao executável e aos testes. |
| Análise semântica | Prevista para a segunda VA; ainda não implementada | A versão atual não verifica declaração, escopo, compatibilidade de tipos ou contexto de `return`, `stop` e `skip`. |
| Geração de código / execução | Não implementada | Não existe gerador de código, interpretador ou execução dos programas `.pk`. |

### <img src="./docs/icons/poke-ball.png" width="26" align="absmiddle" alt="" /> Insígnia do Token (Análise Léxica)

O lexer percorre a entrada e produz `Vec<Token>` e `Vec<Simbolo>`. Cada token contém uma
categoria, o lexema exato e a linha; identificadores guardam o índice da entrada
correspondente na tabela de símbolos.

### <img src="./docs/icons/heal-ball.png" width="26" align="absmiddle" alt="" /> Insígnia Sintática (Análise Sintática)

O parser é descendente recursivo e LL(1): as decisões usam o token atual. A implementação
atual retorna `Result<(), String>`; ela verifica a estrutura, mas não constrói nem imprime
uma AST.

### <img src="./docs/icons/dream-ball.png" width="26" align="absmiddle" alt="" /> Insígnia do Tipo (Análise Semântica)

**Prevista para a segunda VA; ainda não implementada nesta versão.** Apesar de a gramática
reconhecer `int` e `bool`, não há uma etapa que valide tipos, declarações ou escopos.

### <img src="./docs/icons/master-ball.png" width="26" align="absmiddle" alt="" /> Insígnia do Código (Geração / Execução)

**Ainda não implementada.** O PinkPoke Compiler não gera código e não interpreta nem
executa o conteúdo do arquivo-fonte.

### Próximos passos

Possíveis evoluções, fora do escopo da primeira VA:

1. Fazer o parser produzir uma AST.
2. Na segunda VA, adicionar análise semântica para declarações, escopos e compatibilidade
   de tipos.
3. Definir tipos de retorno para funções e validar os comandos `return`, `stop` e `skip`
   conforme o contexto.
4. Escolher uma etapa posterior: geração de código ou interpretação.
5. Ampliar exemplos e testes junto com cada nova regra.

<a id="moveset"></a>

<h2><img src="./docs/icons/tm-fairy.png" width="30" align="absmiddle" alt="" /> Moveset da Linguagem (Sintaxe e Exemplos)</h2>

### Tipos e valores

| Categoria | Elementos reconhecidos |
|---|---|
| Tipos declarados | `int`, `bool` |
| Números | Uma ou mais casas decimais, como `0` e `42` |
| Booleanos | `true`, `false` |
| Identificadores | Começam com letra ASCII e continuam com letras ASCII ou dígitos |

Os tipos fazem parte da sintaxe. O compilador ainda não verifica compatibilidade entre eles.

### Palavras reservadas

```text
int  bool  func  proc  call  exec  if  else  while
return  stop  skip  display  true  false  pink  poke
```

### Operadores e delimitadores

| Grupo | Elementos |
|---|---|
| Atribuição | `=` |
| Aritméticos | `+`, `-`, `*`, `/` |
| Relacionais | `==`, `!=`, `>`, `>=`, `<`, `<=` |
| Delimitadores | `(`, `)`, `{`, `}`, `,` |
| Controle | `if`, `else`, `while`, `stop`, `skip` |
| Chamadas | `call` para função em expressão; `exec` para procedimento como comando |
| Impressão | `display(...)` aceita somente ID, NUM, `true` ou `false` |

### Formas sintáticas principais

```text
Programa       := declarações "pink" Comando { Comando } "poke"
Declaração     := ("int" | "bool") ID { "," ID }
Função         := "func" ID "(" [ Parâmetros ] ")" Bloco
Procedimento   := "proc" ID "(" [ Parâmetros ] ")" Bloco
Atribuição     := ID "=" Expressão
Condicional    := "if" "(" Expressão ")" Comandos [ "else" Comandos ]
Laço           := "while" "(" Expressão ")" Comandos
```

Parâmetros são opcionais e cada parâmetro tem um tipo (`int` ou `bool`). A gramática não
declara o tipo de retorno da função. As expressões permitem chamadas `call`, parênteses,
aritmética com precedência de `*` e `/` sobre `+` e `-`, e no máximo um operador relacional.

### Limites da linguagem atual

- Não há comentários ou literais de texto entre aspas.
- Ponto e vírgula não é um token aceito; a linguagem não exige `;`.
- Identificadores não aceitam `_` nem letras acentuadas.
- `call` não pode ser usado como comando isolado; `exec` é a chamada de procedimento.
- `display` não recebe expressão composta.
- O lexer reconhece delimitadores; o parser verifica a posição deles.

<a id="exemplo"></a>

### Batalha de Exemplo

O exemplo abaixo está em [`exemplos/exemplo.pk`](./exemplos/exemplo.pk) e também é usado
pelos testes do parser.

<details>
<summary>Ver o programa PinkPoke</summary>

```text
int x, soma

func dobro(int a)
{
   int r
   r = a * 2
   return r
}

proc mostrar(int v)
{
   display(v)
}

pink
   x = 0
   soma = 0
   while (x < 10) {
      x = x + 1
      if (x == 2) {
         skip
      }
      soma = soma + call dobro(x)
      if (soma > 20) {
         stop
      }
   }
   exec mostrar(soma)
   display(true)
poke
```

</details>

Para validar a sintaxe:

```console
cargo run -- parse exemplos/exemplo.pk
```

Saída do PinkPoke (sem as mensagens informativas do Cargo):

```text
Análise sintática: programa aceito
```

Essa mensagem não significa que o programa foi executado.

<a id="estrutura"></a>

<h2><img src="./docs/icons/town-map.png" width="30" align="absmiddle" alt="" /> Mapa do Repositório (Estrutura)</h2>

```text
pinkpoke-compiler/
├── Cargo.toml                         # pacote Rust, edição 2024, sem dependências externas
├── Cargo.lock                         # lockfile do Cargo
├── README.md                          # documentação principal
├── .gitignore                         # artefatos de build e regras de exclusão do Git
├── assets/                            # imagem-fonte dos cards da equipe
├── exemplos/
│   └── exemplo.pk                     # exemplo real da linguagem
├── sprites/                           # arquivos-fonte dos ícones temáticos
├── src/
│   ├── lib.rs                         # exporta os módulos
│   ├── lexer.rs                       # analisador léxico
│   ├── main.rs                        # interface de linha de comando
│   └── parser.rs                      # analisador sintático
└── tests/
    ├── lexer.rs                       # testes léxicos
    └── parser.rs                      # testes sintáticos
```

Esta árvore resume os arquivos principais do compilador e seus recursos; os materiais de
apoio foram omitidos para manter o foco na implementação.

<details>
<summary>Compatibilidade com os materiais de estudo</summary>

Materiais complementares podem descrever versões anteriores e mencionar AST ou recursos que
não existem no código atual. Para o comportamento vigente, consulte `src/lexer.rs`,
`src/parser.rs` e `src/main.rs`.

</details>

<a id="executar"></a>

<h2><img src="./docs/icons/hyper-potion.png" width="30" align="absmiddle" alt="" /> Como Compilar e Executar</h2>

### Pré-requisitos

- Rust 1.85 ou superior, para suporte à edição 2024.
- Cargo, incluído na instalação padrão do Rust.
- Git para clonar o repositório.
- Nenhuma crate externa: a seção `[dependencies]` de `Cargo.toml` está vazia.

Confira as ferramentas:

```console
rustc --version
cargo --version
git --version
```

### Clonar e compilar

```console
git clone https://github.com/alinesors/pinkpoke-compiler.git
cd pinkpoke-compiler
cargo build
```

Para uma compilação otimizada:

```console
cargo build --release
```

Não há dependências externas para instalar. Cargo compila o projeto e suas dependências
declaradas; neste repositório, nenhuma crate externa está declarada.

### Executar

```console
cargo run -- exemplos/exemplo.pk
```

O `--` separa os argumentos do Cargo dos argumentos do PinkPoke. Os modos disponíveis são:

| Comando | Resultado |
|---|---|
| `cargo run -- lex exemplos/exemplo.pk` | Executa o lexer e imprime tokens e tabela de símbolos. |
| `cargo run -- parse exemplos/exemplo.pk` | Executa lexer e parser; imprime aceitação ou erro sintático. |
| `cargo run -- exemplos/exemplo.pk` | Modo padrão `tudo`: imprime tokens, tabela e resultado sintático. |

Também é possível instalar o executável localmente:

```console
cargo install --path .
pinkpoke exemplos/exemplo.pk
```

### Rodar os testes

```console
cargo test
```

Para selecionar uma suíte:

```console
cargo test --test lexer
cargo test --test parser
```

Os testes cobrem maior casamento, tabela de símbolos, linhas, erros léxicos e construções
sintáticas válidas e inválidas.

<a id="equipe"></a>

<h2><img src="./docs/icons/destiny-knot.png" width="30" align="absmiddle" alt="" /> Equipe</h2>

<p align="center">
  <img src="./docs/trainer-cards.png" alt="Trainer ID Cards - Equipe PinkPoke" width="80%" />
</p>

| Integrante | Perfil |
|---|---|
| [**Aline Fernanda Soares Silva**](https://github.com/alinesors)<br><sub>@alinesors</sub> | [GitHub](https://github.com/alinesors) |
| [**Clauderson Branco Xavier**](https://github.com/ClaudersonXavier)<br><sub>@ClaudersonXavier</sub> |  [GitHub](https://github.com/ClaudersonXavier)  |

<h3><img src="./docs/icons/shiny-charm.png" width="26" align="absmiddle" alt="" /> Orientação Acadêmica</h3>

- **Orientadora:** Prof.ª Maria Aparecida Amorim Sibaldo de Carvalho
- **Disciplina:** Compiladores

<div align="center">

Projeto acadêmico desenvolvido para estudar análise léxica e sintática.

**pinkpoke-compiler | PinkPoke Compiler**

</div>
