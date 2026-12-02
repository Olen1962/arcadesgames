# CHECKLIST.md
## Verificação e evolução da biblioteca visual Rust

**Versão:** 1.2  
**Documento associado:** `PROJECTO.md`

### 1. Estrutura e integração

- [x] Confirmar que `libs.rs` é o ficheiro central da biblioteca visual.
- [x] Garantir que pode ser copiado directamente para outro projecto.
- [x] Confirmar integração através de `mod libs;`.
- [x] Evitar tornar obrigatória a criação de uma crate independente.
- [ ] Manter o código organizado, legível e documentado.
- [x] Preservar uma versão de referência sob controlo de versões.

### 2. Independência de GTK

- [x] Confirmar ausência de dependência directa de GTK4 no código e no `Cargo.toml`.
- [x] Confirmar ausência de dependência directa de gtk-rs no código e no `Cargo.toml`.
- [ ] Eliminar dependências indirectas de GTK, quando existam alternativas.
- [x] Não confundir semelhança visual com dependência técnica.
- [x] Preservar a identidade visual própria, inspirada no GTK/Adwaita.

### 3. Identidade e elementos visuais

- [ ] Definir e manter uma paleta de cores coerente.
- [ ] Definir tipografia e hierarquia textual.
- [ ] Implementar apresentação de botões.
- [ ] Implementar painéis e contentores.
- [ ] Implementar margens e espaçamentos.
- [ ] Implementar contornos e separadores.
- [ ] Definir estados visuais dos controlos.
- [ ] Avaliar suporte a temas claros e escuros.
- [ ] Garantir coerência entre os elementos existentes e os novos.

### 4. Separação funcional

- [ ] Manter `libs.rs` dedicado à apresentação visual.
- [ ] Não incorporar funcionalidades específicas sem necessidade.
- [ ] Separar menus, diálogos e outras funcionalidades em módulos próprios.
- [ ] Separar mecanismos de áudio e gestão de ficheiros.
- [ ] Permitir que módulos funcionais utilizem a apresentação visual comum.
- [ ] Evitar duplicação de código entre aplicações.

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

- [ ] Garantir que o ficheiro pode ser utilizado noutros projectos.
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

---

**Regra permanente:** a biblioteca visual determina como os elementos são apresentados; as bibliotecas funcionais determinam o que os elementos fazem; as aplicações determinam como essas funcionalidades são utilizadas.
