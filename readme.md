# 🚀 CurriculoGenerator

> Um gerador de currículos **100% privado, ultrarrápido e otimizado para ATS** (Applicant Tracking Systems), desenvolvido em **Rust (WebAssembly)** e executado inteiramente no lado do cliente (client-side) direto no navegador.

[![Deploy GitHub Pages]](https://vdecamargo.github.io/curriculo-generator/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-WebAssembly-orange.svg)](https://www.rust-lang.org/)

---

## 🎯 Sobre o Projeto

O **CurriculoGenerator** nasceu para resolver um problema comum: ferramentas tradicionais de currículo cobram assinaturas, expõem seus dados pessoais em servidores de terceiros ou geram arquivos mal formatados que são rejeitados por robôs de recrutamento (ATS). 

Com uma arquitetura moderna baseada em **Rust compilado para WebAssembly (Wasm)**, este aplicativo processa validações e formatações de layout em velocidade nativa, garantindo que seus dados nunca saiam do seu próprio dispositivo.

---

## 🛠️ Stack Tecnológica

* **Core & Lógica:** [Rust](https://www.rust-lang.org/) (Segurança de memória e alta performance)
* **Compilação Web:** [wasm-pack](https://rustwasm.github.io/wasm-pack/) (Ponte entre Rust e JavaScript)
* **Interface (Frontend):** HTML5, CSS3 Semântico (Zero dependências pesadas de CSS) e JavaScript Vanilla (Módulos ES6)
* **Deploy & Hospedagem:** [GitHub Pages](https://pages.github.com/) & [GitHub Actions](https://github.features.com/actions/) (CI/CD Automatizado)

---

## ✨ Principais Funcionalidades

* 🔒 **100% Privado:** Seus dados confidenciais processados direto no navegador via WebAssembly. Sem envio de dados para servidores externos.
* 🤖 **Validador ATS Integrado:** Analisa seu currículo em busca de falhas estruturais, verbos de ação e palavras-chave que reprovam em sistemas de triagem automática.
* 📄 **Exportação e Importação em JSON:** Salve seus dados em um arquivo local e importe de volta a qualquer momento para continuar editando.
* ⚡ **Performance Nativa:** Graças ao Rust/Wasm, a validação e renderização ocorrem instantaneamente.
* ⌨️ **Atalhos de Teclado:** 
  * `Ctrl + Enter`: Executa a Validação ATS.
  * `Ctrl + S`: Exporta os dados do currículo em formato JSON.

---

## 🚀 Como Executar Localmente

Se você deseja rodar ou modificar o projeto na sua máquina de desenvolvimento, siga os passos abaixo:

1. **Pré-requisitos:**
   * Ter o [Rust instalado](https://www.rustup.rs/)
   * Ter o `wasm-pack` instalado (`cargo install wasm-pack`)

2. **Clone o repositório:**
   ```bash
   git clone [https://github.com/SEU_USUARIO/SEU_REPOSITORIO.git](https://github.com/SEU_USUARIO/SEU_REPOSITORIO.git)
   cd SEU_REPOSITORIO

   ## 📦 Dependências e Licenças de Terceiros

O motor em Rust deste projeto é construído sobre o ombro de gigantes open-source da comunidade:

* **[wasm-bindgen](https://github.scom/rustwasm/wasm-bindgen)** (Licença MIT / Apache-2.0) – Facilita a comunicação e interoperabilidade entre JavaScript e código Rust compilado para WebAssembly.
* **[serde](https://serde.rs/) & serde_json** (Licença MIT / Apache-2.0) – Framework robusto e eficiente para serialização e desserialização de estruturas de dados em JSON.
* **[console_error_panic_hook](https://github.com/rustwasm/console_error_panic_hook)** (Licença MIT / Apache-2.0) – Redireciona mensagens de pânico do Rust para o console do navegador (`console.error`), facilitando o debug no frontend.
* Os textos integrais das licenças de terceiros estão disponíveis em [THIRD_PARTY_LICENSES.txt](./THIRD_PARTY_LICENSES.txt).

## 📄 Licença
Este projeto está licenciado sob a **Licença MIT** — consulte o arquivo [LICENSE](./LICENSE).
