use wasm_bindgen::prelude::*;

mod ats;
mod pdf;

use ats::{Education, Experience, PersonalInfo, Project};
pub use ats::{validate_resume, ResumeData};
pub use pdf::{generate_pdf, PdfOptions};

#[wasm_bindgen]
pub struct ResumeValidator;

#[wasm_bindgen]
impl ResumeValidator {
    /// Valida o currículo contra as regras de ATS e retorna o resultado como JSON.
    #[wasm_bindgen]
    pub fn validate(json_input: &str) -> Result<String, JsValue> {
        let data: ResumeData = serde_json::from_str(json_input)
            .map_err(|e| JsValue::from_str(&format!("Erro ao interpretar o JSON: {}", e)))?;

        let result = validate_resume(&data);

        serde_json::to_string(&result)
            .map_err(|e| JsValue::from_str(&format!("Erro ao serializar resultado: {}", e)))
    }

    /// Gera o PDF do currículo e retorna os bytes para o JavaScript.
    #[wasm_bindgen]
    pub fn generate_pdf(
        json_input: &str,
        options_json: Option<String>,
    ) -> Result<Vec<u8>, JsValue> {
        let data: ResumeData = serde_json::from_str(json_input)
            .map_err(|e| JsValue::from_str(&format!("Erro ao interpretar o JSON: {}", e)))?;

        let options: PdfOptions = options_json
            .as_deref()
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default();

        Ok(generate_pdf(&data, &options))
    }

    /// Retorna um currículo de exemplo para preencher o formulário na primeira execução.
    #[wasm_bindgen]
    pub fn get_default_resume() -> String {
        let default = ResumeData {
            personal_info: PersonalInfo {
                full_name: "Seu Nome Completo".to_string(),
                email: "seu.email@exemplo.com".to_string(),
                phone: "(00) 00000-0000".to_string(),
                location: "Cidade, Estado".to_string(),
                linkedin: "linkedin.com/in/seu-perfil".to_string(),
                website: "".to_string(),
            },
            summary: "Profissional com experiência em desenvolvimento de software, \
                      focado em performance, qualidade de código e entrega de valor."
                .to_string(),
            experience: vec![Experience {
                company: "Empresa Exemplo".to_string(),
                position: "Desenvolvedor de Software".to_string(),
                start_date: "01/2020".to_string(),
                end_date: "12/2023".to_string(),
                current: false,
                description: "Desenvolvi e otimizei aplicações web de alto tráfego, \
                              liderei a migração para arquitetura de microsserviços e \
                              implementei pipelines de CI/CD."
                    .to_string(),
            }],
            education: vec![Education {
                institution: "Universidade Exemplo".to_string(),
                degree: "Bacharelado".to_string(),
                field: "Ciência da Computação".to_string(),
                start_date: "01/2016".to_string(),
                end_date: "12/2019".to_string(),
                gpa: "".to_string(),
            }],
            skills: vec![
                "Rust".to_string(),
                "WebAssembly".to_string(),
                "JavaScript".to_string(),
                "TypeScript".to_string(),
                "Git".to_string(),
            ],
            projects: vec![Project {
                name: "Projeto Exemplo".to_string(),
                description: "Ferramenta open source com mais de 500 estrelas no GitHub."
                    .to_string(),
                technologies: vec!["Rust".to_string(), "WASM".to_string()],
                url: "https://github.com/seu-usuario/projeto".to_string(),
            }],
        };

        serde_json::to_string_pretty(&default).unwrap_or_default()
    }
}

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}