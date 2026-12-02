# PROJECTO.md
## Biblioteca visual comum em Rust

**Versão:** 1.2  
**Estado:** Em desenvolvimento

### 1. Objectivo

Desenvolver uma base visual comum, escrita em Rust, que possa ser reutilizada em diferentes aplicações e sistemas operativos.

O objectivo é que cada aplicação possa ser compilada para o sistema de destino através do Cargo, procurando produzir executáveis tão autónomos quanto tecnicamente possível.

A apresentação visual deverá manter uma identidade coerente, inspirada no aspecto GTK/Adwaita, mas sem utilizar GTK4 nem gtk-rs.

### 2. O ficheiro central: `libs.rs`

A biblioteca visual será inicialmente constituída por um único ficheiro:

```rust
mod libs;
use libs::*;
```

Este ficheiro deverá:

- Ser directamente copiável para qualquer projecto Rust.
- Reunir os elementos e mecanismos de apresentação visual comuns.
- Ser independente de GTK4 e gtk-rs.
- Evitar dependências desnecessárias de bibliotecas nativas específicas.
- Evoluir progressivamente com as necessidades dos diferentes projectos.
- Manter compatibilidade e coerência entre as aplicações que o utilizem.

Não se pretende criar, nesta fase, uma crate obrigatória ou uma estrutura complexa de instalação. A unidade reutilizável é o próprio ficheiro `.rs`.

### 3. Identidade visual

A apresentação deverá seguir uma linha visual consistente, inspirada no GTK/Adwaita.

A biblioteca poderá integrar progressivamente:

- Tipografia e hierarquia textual.
- Cores e paletas.
- Temas claros e escuros.
- Botões e controlos visuais.
- Painéis, caixas e contentores.
- Margens, espaçamentos e alinhamentos.
- Contornos, separadores e estados visuais.
- Elementos de desenho e apresentação.

A identidade visual deve ser reconhecível e consistente nos diferentes sistemas operativos.

**GTK-like na apresentação não significa dependência de GTK.**

### 4. Separação de responsabilidades

A arquitectura deverá respeitar três níveis:

**Biblioteca visual — `libs.rs`**

Determina como os elementos são apresentados.

**Bibliotecas funcionais**

Determinam o que os elementos fazem. Exemplos: menus, diálogos, áudio, gestão de ficheiros e outras funcionalidades específicas.

**Aplicações**

Determinam como essas funcionalidades são utilizadas e combinadas.

As funcionalidades não devem ser incorporadas indiscriminadamente em `libs.rs`. Quando necessário, deverão existir módulos ou ficheiros próprios, que poderão recorrer à biblioteca visual.

### 5. Portabilidade e compilação

A portabilidade é um requisito central.

Pretende-se suportar, de acordo com as possibilidades técnicas de cada dependência:

- Linux.
- FreeBSD.
- Windows.
- macOS.

O processo de compilação deverá privilegiar:

```bash
cargo build --release
```

Cada sistema operativo e arquitectura terá o seu próprio executável. Não se pretende um único binário universal.

Deverão ser minimizadas as dependências externas e evitadas dependências nativas exclusivas sempre que existam alternativas adequadas.

Importa distinguir:

- Um único ficheiro-fonte `libs.rs` não significa ausência absoluta de dependências.
- Se forem utilizados crates externos, estes terão de estar declarados no `Cargo.toml` da aplicação.
- A incorporação estática de todas as bibliotecas do sistema operativo nem sempre é possível.
- As dependências inevitáveis deverão ser identificadas e documentadas.

### 6. Reutilização pública

`libs.rs` deverá poder ser utilizado por qualquer programador nos seus próprios projectos.

A versão de referência será preservada e mantida sob controlo de versões. As aplicações poderão incorporar uma cópia da versão pretendida.

A disponibilização pública deverá ser acompanhada por uma licença de utilização adequada. A escolha da licença fica pendente de decisão.

### 7. Evolução

A biblioteca não é um conjunto fechado de funcionalidades.

Sempre que um projecto necessitar de um novo elemento visual, deverá avaliar-se se esse elemento tem utilidade geral. Se tiver, será integrado na versão de referência de `libs.rs`, mantendo a coerência com os elementos existentes.

As alterações deverão preservar, sempre que possível, a compatibilidade com os projectos anteriores.

### 8. Princípio fundamental

Uma única biblioteca visual reutilizável, independente de GTK, com identidade própria e coerente, capaz de acompanhar a evolução de diferentes aplicações Rust e de ser utilizada livremente por outros programadores.
