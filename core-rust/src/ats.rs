use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ResumeData {
    pub personal_info: PersonalInfo,
    pub summary: String,
    pub experience: Vec<Experience>,
    pub education: Vec<Education>,
    pub skills: Vec<String>,
    pub projects: Vec<Project>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PersonalInfo {
    pub full_name: String,
    pub email: String,
    pub phone: String,
    pub location: String,
    pub linkedin: String,
    pub website: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Experience {
    pub company: String,
    pub position: String,
    pub start_date: String,
    pub end_date: String,
    pub current: bool,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Education {
    pub institution: String,
    pub degree: String,
    pub field: String,
    pub start_date: String,
    pub end_date: String,
    pub gpa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Project {
    pub name: String,
    pub description: String,
    pub technologies: Vec<String>,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ATSValidationResult {
    pub score: u8,
    pub passed: bool,
    pub issues: Vec<ATSIssue>,
    pub suggestions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ATSIssue {
    pub severity: String, // "critical" | "high" | "medium"
    pub field: String,
    pub message: String,
}

pub fn validate_resume(data: &ResumeData) -> ATSValidationResult {
    let mut issues = Vec::new();
    let mut suggestions = Vec::new();
    let mut score: i32 = 100;

    validate_personal_info(&data.personal_info, &mut issues, &mut suggestions, &mut score);
    validate_summary(&data.summary, &mut issues, &mut suggestions, &mut score);
    validate_experience(&data.experience, &mut issues, &mut suggestions, &mut score);
    validate_education(&data.education, &mut issues, &mut suggestions, &mut score);
    validate_skills(&data.skills, &mut issues, &mut suggestions, &mut score);
    validate_projects(&data.projects, &mut issues, &mut suggestions, &mut score);

    let score = score.clamp(0, 100) as u8;
    let passed = score >= 70 && !issues.iter().any(|i| i.severity == "critical");

    ATSValidationResult {
        score,
        passed,
        issues,
        suggestions,
    }
}

fn deduct(score: &mut i32, points: i32) {
    *score -= points;
}

fn validate_personal_info(
    info: &PersonalInfo,
    issues: &mut Vec<ATSIssue>,
    suggestions: &mut Vec<String>,
    score: &mut i32,
) {
    if info.full_name.trim().is_empty() {
        issues.push(ATSIssue {
            severity: "critical".into(),
            field: "personal_info.full_name".into(),
            message: "Nome completo é obrigatório".into(),
        });
        deduct(score, 20);
    }

    if info.email.trim().is_empty() {
        issues.push(ATSIssue {
            severity: "critical".into(),
            field: "personal_info.email".into(),
            message: "E-mail é obrigatório".into(),
        });
        deduct(score, 20);
    } else if !is_valid_email(&info.email) {
        issues.push(ATSIssue {
            severity: "critical".into(),
            field: "personal_info.email".into(),
            message: "Formato de e-mail inválido".into(),
        });
        deduct(score, 15);
    }

    if info.phone.trim().is_empty() {
        issues.push(ATSIssue {
            severity: "high".into(),
            field: "personal_info.phone".into(),
            message: "Telefone é recomendado para contato".into(),
        });
        deduct(score, 10);
    }

    if info.location.trim().is_empty() {
        suggestions.push("Adicione sua localização (cidade, estado/país)".into());
        deduct(score, 5);
    }

    if !info.linkedin.trim().is_empty()
        && !info.linkedin.contains("linkedin.com")
        && !info.linkedin.starts_with("http")
    {
        issues.push(ATSIssue {
            severity: "medium".into(),
            field: "personal_info.linkedin".into(),
            message: "LinkedIn deve ser uma URL válida".into(),
        });
        deduct(score, 5);
    }
}

fn validate_summary(
    summary: &str,
    issues: &mut Vec<ATSIssue>,
    suggestions: &mut Vec<String>,
    score: &mut i32,
) {
    let word_count = summary.split_whitespace().count();

    if summary.trim().is_empty() {
        issues.push(ATSIssue {
            severity: "high".into(),
            field: "summary".into(),
            message: "Resumo profissional é altamente recomendado".into(),
        });
        deduct(score, 15);
    } else if word_count < 20 {
        suggestions.push("Expanda seu resumo para pelo menos 20 palavras".into());
        deduct(score, 5);
    } else if word_count > 100 {
        suggestions.push("Considere reduzir o resumo para 50–100 palavras".into());
    }
}

fn validate_experience(
    experience: &[Experience],
    issues: &mut Vec<ATSIssue>,
    suggestions: &mut Vec<String>,
    score: &mut i32,
) {
    if experience.is_empty() {
        issues.push(ATSIssue {
            severity: "high".into(),
            field: "experience".into(),
            message: "Adicione pelo menos uma experiência profissional".into(),
        });
        deduct(score, 15);
        return;
    }

    let action_words = [
        "desenvolvi", "criei", "liderei", "gerenciei", "implementei", "otimizei",
        "aumentei", "reduzi", "projetei", "entreguei", "developed", "led", "managed",
        "implemented", "designed", "created",
    ];

    let mut used_action_word = false;

    for (i, exp) in experience.iter().enumerate() {
        if exp.company.trim().is_empty() {
            issues.push(ATSIssue {
                severity: "high".into(),
                field: format!("experience[{}].company", i),
                message: "Nome da empresa é obrigatório".into(),
            });
            deduct(score, 10);
        }

        if exp.position.trim().is_empty() {
            issues.push(ATSIssue {
                severity: "high".into(),
                field: format!("experience[{}].position", i),
                message: "Cargo é obrigatório".into(),
            });
            deduct(score, 10);
        }

        if exp.start_date.trim().is_empty() {
            suggestions.push(format!(
                "Informe a data de início em '{}'",
                exp.position
            ));
            deduct(score, 3);
        }

        if exp.description.trim().is_empty() {
            suggestions.push(format!(
                "Adicione descrição detalhada para '{}'",
                exp.position
            ));
            deduct(score, 5);
        } else {
            let desc = exp.description.to_lowercase();
            if action_words.iter().any(|w| desc.contains(w)) {
                used_action_word = true;
            }
        }
    }

    if !used_action_word {
        suggestions.push(
            "Use verbos de ação nas descrições (desenvolvi, liderei, implementei, otimizei...)"
                .into(),
        );
        deduct(score, 5);
    }
}

fn validate_education(
    education: &[Education],
    issues: &mut Vec<ATSIssue>,
    suggestions: &mut Vec<String>,
    score: &mut i32,
) {
    if education.is_empty() {
        suggestions.push("Adicione sua formação acadêmica".into());
        deduct(score, 10);
        return;
    }

    for (i, edu) in education.iter().enumerate() {
        if edu.institution.trim().is_empty() {
            issues.push(ATSIssue {
                severity: "high".into(),
                field: format!("education[{}].institution", i),
                message: "Instituição de ensino é obrigatória".into(),
            });
            deduct(score, 10);
        }

        if edu.degree.trim().is_empty() {
            issues.push(ATSIssue {
                severity: "high".into(),
                field: format!("education[{}].degree", i),
                message: "Grau acadêmico é obrigatório".into(),
            });
            deduct(score, 10);
        }
    }
}

fn validate_skills(
    skills: &[String],
    issues: &mut Vec<ATSIssue>,
    suggestions: &mut Vec<String>,
    score: &mut i32,
) {
    if skills.is_empty() {
        issues.push(ATSIssue {
            severity: "high".into(),
            field: "skills".into(),
            message: "Adicione habilidades técnicas (palavras-chave para o ATS)".into(),
        });
        deduct(score, 15);
    } else if skills.len() < 5 {
        suggestions.push("Adicione mais habilidades (mínimo de 5 recomendadas)".into());
        deduct(score, 5);
    } else if skills.len() > 20 {
        suggestions.push("Considere reduzir para as 10–15 habilidades mais relevantes".into());
    }
}

fn validate_projects(
    projects: &[Project],
    issues: &mut Vec<ATSIssue>,
    suggestions: &mut Vec<String>,
    score: &mut i32,
) {
    for (i, proj) in projects.iter().enumerate() {
        if proj.name.trim().is_empty() {
            issues.push(ATSIssue {
                severity: "medium".into(),
                field: format!("projects[{}].name", i),
                message: "Nome do projeto é obrigatório".into(),
            });
            deduct(score, 5);
        }

        if proj.technologies.is_empty() && !proj.name.trim().is_empty() {
            suggestions.push(format!(
                "Adicione as tecnologias usadas em '{}'",
                proj.name
            ));
            deduct(score, 3);
        }
    }
}

fn is_valid_email(email: &str) -> bool {
    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 {
        return false;
    }
    let (local, domain) = (parts[0], parts[1]);

    if local.is_empty() || domain.is_empty() || !domain.contains('.') {
        return false;
    }

    domain.split('.').all(|p| !p.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_email() {
        assert!(is_valid_email("test@example.com"));
        assert!(is_valid_email("user.name@domain.com.br"));
        assert!(!is_valid_email("invalid"));
        assert!(!is_valid_email("@domain.com"));
        assert!(!is_valid_email("user@"));
        assert!(!is_valid_email("user@domain"));
    }
}