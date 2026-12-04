# CHECKLIST.md
## Verificação e evolução da biblioteca visual Rust

**Versão:** 1.2  
**Documento associado:** `PROJECTO.md`

### 1. Estrutura e integração

- [x] Confirmar que `libs.rs` é o ficheiro central da biblioteca visual.
- [x] Garantir que pode ser copiado directamente para outro projecto.
- [x] Confirmar integração através de `mod libs;`.
- [x] Evitar tornar obrigatória a criação de uma crate independente.
- [x] Manter o código organizado, legível e documentado.
- [x] Preservar uma versão de referência sob controlo de versões.

### 2. Independência de GTK

- [x] Confirmar ausência de dependência directa de GTK4 no código e no `Cargo.toml`.
- [x] Confirmar ausência de dependência directa de gtk-rs no código e no `Cargo.toml`.
- [ ] Eliminar dependências indirectas de GTK, quando existam alternativas.
- [x] Não confundir semelhança visual com dependência técnica.
- [x] Preservar a identidade visual própria, inspirada no GTK/Adwaita.

### 3. Identidade e elementos visuais

- [x] Definir e manter uma paleta de cores coerente.
- [x] Definir tipografia e hierarquia textual.
- [x] Implementar apresentação de botões.
- [x] Implementar painéis e contentores.
- [x] Implementar margens e espaçamentos.
- [x] Implementar contornos e separadores.
- [x] Definir estados visuais dos controlos.
- [x] Avaliar suporte a temas claros e escuros.
- [ ] Garantir coerência entre os elementos existentes e os novos.

### 4. Separação funcional

- [x] Manter `libs.rs` dedicado à apresentação visual comum.
- [x] Não incorporar funcionalidades específicas da aplicação sem necessidade.
- [ ] Separar menus, diálogos e outras funcionalidades reutilizáveis em módulos próprios, quando existirem.
- [x] Manter o mecanismo de áudio em módulo próprio (`audio.rs`).
- [x] Separar o motor de áudio genérico dos efeitos sonoros específicos de cada jogo.
- [ ] Manter a gestão de ficheiros em módulo próprio, caso venha a ser implementada.
- [x] Permitir que a aplicação combine a apresentação visual comum com os módulos funcionais.
- [ ] Evitar duplicação de código entre aplicações.

**Resultado da auditoria ao código actual:**
- `libs.rs` não importa nem utiliza `rodio`, áudio, diálogos de ficheiros ou operações de gestão de ficheiros. As operações de leitura de ficheiros e execução de `fc-match` destinam-se exclusivamente à detecção de preferências visuais e à instalação de fontes.
- `audio.rs` contém apenas o motor genérico de áudio (`Beeper`), sem depender da biblioteca visual.
- `impact_audio.rs` associa os sons concretos ao jogo Impact!, utilizando o motor genérico de `audio.rs`.
- `main.rs` integra `libs.rs` na aplicação; o menu principal é específico desta aplicação e permanece na camada de composição.
- A apresentação gráfica específica do jogo continua junto da lógica do jogo. Não foi movida para `libs.rs`, pois não constitui um componente visual genérico reutilizável.

### 5. Portabilidade

- [ ] Avaliar compilação em Linux.
- [ ] Avaliar compilação em FreeBSD.
- [ ] Avaliar compilação em Windows.
- [ ] Avaliar compilação em macOS.
- [ ] Identificar dependências específicas de cada sistema.
- [ ] Evitar dependências nativas exclusivas sempre que possível.
- [ ] Verificar diferenças de comportamento e apresentação entre plataformas.

### 6. Dependências e executáveis

- [ ] Rever todas as dependências do `Cargo.toml`.
- [ ] Justificar a utilização de cada crate externa.
- [ ] Distinguir dependências Rust de bibliotecas nativas do sistema.
- [ ] Verificar se as dependências podem ser incorporadas no executável.
- [ ] Identificar as dependências que terão de existir no sistema de destino.
- [ ] Testar `cargo build --release` em cada plataforma suportada.
- [ ] Testar os executáveis numa instalação limpa, sempre que possível.
- [ ] Documentar as limitações que não possam ser eliminadas.

### 7. Reutilização e evolução

- [x] Definir API pública neutra (`VisualConfig`, `VisualPalette` e `widgets`).
- [x] Preservar aliases para compatibilidade com a API histórica.
- [x] Criar um projecto de demonstração independente em `examples/visual-library-demo/`, com cópia própria de `libs.rs`.
- [x] Validar por compilação e execução a reutilização através do projecto independente mínimo.
- [ ] Manter uma versão de referência actualizada.
- [ ] Registar as alterações relevantes.
- [ ] Avaliar se novos elementos visuais são de utilidade geral.
- [ ] Integrar novas capacidades sem comprometer as existentes.
- [ ] Evitar alterações incompatíveis sem necessidade.
- [ ] Testar os projectos que já utilizam versões anteriores.

### 8. Licenciamento

- [ ] Escolher uma licença que permita a reutilização pública.
- [ ] Incluir a licença no repositório.
- [ ] Identificar eventuais dependências com licenças próprias.
- [ ] Documentar as condições de reutilização.

### 9. Critérios de aceitação

A biblioteca será considerada numa versão utilizável quando:

- [ ] `libs.rs` puder ser copiado para outro projecto Rust.
- [ ] A integração não exigir GTK4 nem gtk-rs.
- [ ] A apresentação mantiver uma identidade visual coerente.
- [ ] As responsabilidades visuais e funcionais estiverem separadas.
- [ ] As dependências estiverem identificadas.
- [ ] A compilação e execução tiverem sido verificadas nas plataformas declaradas como suportadas.
- [ ] A reutilização pública estiver devidamente licenciada.

### 10. Registo de validação — 2026-12-02

**Aplicação:** arcade-games  
**Sistema testado:** FreeBSD

- [x] Confirmar execução funcional da aplicação no ambiente FreeBSD.
- [x] Confirmar funcionamento visual do jogo Impact! após os ajustes ao HUD.
- [x] Confirmar efeito NEON.
- [x] Confirmar cores e apresentação dos indicadores de pontuação, vidas e nível.
- [x] Confirmar alinhamento do título Impact relativamente ao campo de jogo.
- [x] Confirmar, por teste do utilizador, que o resultado funciona como previsto.

**Limites desta validação:**
- Este registo documenta o teste funcional efectuado no FreeBSD.
- Não certifica ainda uma compilação de produção com `cargo build --release`.
- Não substitui os testes de portabilidade em Linux, Windows ou macOS.
- As verificações de instalação limpa e dependências nativas continuam pendentes.

**Estado Git no momento do registo:**
- Branch local `main` sincronizada com `origin/main`.
- Working tree limpa.
- Alterações visuais incluídas nos commits `2bbc193` e `a6cde7d`.

---

**Regra permanente:** a biblioteca visual determina como os elementos são apresentados; as bibliotecas funcionais determinam o que os elementos fazem; as aplicações determinam como essas funcionalidades são utilizadas.


### 11. Registo de validação — 2026-12-04

**Aplicação:** arcade-games  
**Sistema testado:** FreeBSD

- [x] API visual migrada para os nomes neutros `VisualConfig`, `VisualPalette` e `widgets`.
- [x] Aliases históricos mantidos para compatibilidade.
- [x] Aplicação actualizada para consumir a API neutra.
- [x] Utilizador confirmou arranque, menu, jogo, regresso ao menu e saída.
- [x] Criar projecto mínimo independente que incorpora uma cópia de `libs.rs` e declara apenas `eframe` / `egui`.
- [x] Compilar e executar o projecto independente no sistema de teste.
- [ ] Validar compilação de produção e portabilidade noutros sistemas.

**Nota:** a biblioteca continua a utilizar `egui` / `eframe` como backend gráfico. A sua reutilização exige declarar estas dependências no `Cargo.toml` do projecto que a incorporar.


### 12. Demonstração independente — 2026-12-04

**Localização:** `examples/visual-library-demo/`

- [x] Criar manifesto Cargo próprio, sem dependências de áudio ou do jogo.
- [x] Incorporar uma cópia integral de `src/libs.rs`.
- [x] Criar aplicação de demonstração sem importar módulos do Arcade-Games.
- [x] Demonstrar componentes e configuração visual reutilizáveis.
- [x] Documentar execução e incorporação noutros projectos.
- [x] Confirmar `cargo check` / `cargo run` no FreeBSD, com execução visual confirmada pelo utilizador.
- [x] Confirmar compilação optimizada com `cargo build --release` no FreeBSD (resultado comunicado pelo utilizador em 2026-12-04).
- [x] Identificar a linha vertical como scrollbar (não é cursor nem defeito); confirmar funcionamento da roda do rato, realce ao passar o ponteiro e cor associada à cor de destaque.

**Validação final — utilizador, 2026-12-04:** `cargo run --release` executado com sucesso no FreeBSD. O utilizador confirmou que os componentes, controlos, temas e restantes funcionalidades estão correctos. A scrollbar apresenta a cor de destaque; a linha anteriormente confundida com cursor é comportamento normal da barra de deslocamento.

- [x] Validar a cópia independente actualizada de `libs.rs`, incluindo `VisualConfig::scrollbar_style()`, através de compilação Release e execução visual no FreeBSD.
- [x] Confirmar que a demonstração permanece independente dos módulos do jogo e do áudio.
