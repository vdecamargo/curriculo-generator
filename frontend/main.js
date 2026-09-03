import init, { ResumeValidator } from './pkg/curriculo_generator_core.js';

// Torna a remoção global IMEDIATAMENTE para que os botões de remover funcionem sempre
window.removeItem = function(btn) {
    btn.closest('[data-form]')?.remove();
    collectFormData();
    updatePreview();
};

let resumeData = {
    personal_info: { full_name: '', email: '', phone: '', location: '', linkedin: '', website: '' },
    summary: '',
    experience: [],
    education: [],
    skills: [],
    projects: []
};

let experienceCount = 0;
let educationCount = 0;
let projectCount = 0;
let wasmReady = false;

const $ = (id) => document.getElementById(id);

function esc(s) {
    return String(s ?? '').replace(/[&<>"']/g, (c) =>
        ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
}

async function main() {
    setupEventListeners();
    updatePreview(); 

    try {
        await init();
        wasmReady = true;
        console.log('WASM inicializado com sucesso!');
        loadDefaultData();
    } catch (error) {
        console.error('Erro ao inicializar o WASM:', error);
        $('preview').innerHTML = `
            <div class="msg-error">
                <h3>Erro ao carregar o Motor WebAssembly</h3>
                <p>${esc(error.message)}</p>
                <p>Verifique se você compilou o projeto rodando o wasm-pack e se está usando um servidor local.</p>
            </div>`;
    }
}

function loadDefaultData() {
    if (!wasmReady) return;
    const defaultJson = ResumeValidator.get_default_resume();
    resumeData = JSON.parse(defaultJson);
    populateForm();
    collectFormData();
    updatePreview();
}

function populateForm() {
    $('fullName').value = resumeData.personal_info.full_name || '';
    $('email').value = resumeData.personal_info.email || '';
    $('phone').value = resumeData.personal_info.phone || '';
    $('location').value = resumeData.personal_info.location || '';
    $('linkedin').value = resumeData.personal_info.linkedin || '';
    $('website').value = resumeData.personal_info.website || '';
    $('summary').value = resumeData.summary || '';
    $('skills').value = (resumeData.skills || []).join(', ');

    $('experienceList').innerHTML = '';
    experienceCount = 0;
    (resumeData.experience || []).forEach((exp) => addExperienceForm(exp));
    if (experienceCount === 0) addExperienceForm();

    $('educationList').innerHTML = '';
    educationCount = 0;
    (resumeData.education || []).forEach((edu) => addEducationForm(edu));
    if (educationCount === 0) addEducationForm();

    $('projectsList').innerHTML = '';
    projectCount = 0;
    (resumeData.projects || []).forEach((proj) => addProjectForm(proj));
}

function collectFormData() {
    resumeData.personal_info = {
        full_name: $('fullName').value,
        email: $('email').value,
        phone: $('phone').value,
        location: $('location').value,
        linkedin: $('linkedin').value,
        website: $('website').value
    };
    resumeData.summary = $('summary').value;

    resumeData.experience = [];
    for (let i = 0; i < experienceCount; i++) {
        const exp = {
            company: $(`exp_company_${i}`)?.value || '',
            position: $(`exp_position_${i}`)?.value || '',
            start_date: $(`exp_start_${i}`)?.value || '',
            end_date: $(`exp_end_${i}`)?.value || '',
            current: $(`exp_current_${i}`)?.checked || false,
            description: $(`exp_description_${i}`)?.value || ''
        };
        if (exp.company || exp.position) resumeData.experience.push(exp);
    }

    resumeData.education = [];
    for (let i = 0; i < educationCount; i++) {
        const edu = {
            institution: $(`edu_institution_${i}`)?.value || '',
            degree: $(`edu_degree_${i}`)?.value || '',
            field: $(`edu_field_${i}`)?.value || '',
            start_date: $(`edu_start_${i}`)?.value || '',
            end_date: $(`edu_end_${i}`)?.value || '',
            gpa: $(`edu_gpa_${i}`)?.value || ''
        };
        if (edu.institution || edu.degree) resumeData.education.push(edu);
    }

    resumeData.skills = $('skills').value.split(',').map((s) => s.trim()).filter(Boolean);

    resumeData.projects = [];
    for (let i = 0; i < projectCount; i++) {
        const proj = {
            name: $(`proj_name_${i}`)?.value || '',
            description: $(`proj_description_${i}`)?.value || '',
            technologies: ($(`proj_tech_${i}`)?.value || '').split(',').map((t) => t.trim()).filter(Boolean),
            url: $(`proj_url_${i}`)?.value || ''
        };
        if (proj.name) resumeData.projects.push(proj);
    }
}

function setupEventListeners() {
    ['fullName', 'email', 'phone', 'location', 'linkedin', 'website', 'summary', 'skills'].forEach((id) => {
        $(id)?.addEventListener('input', () => { collectFormData(); updatePreview(); });
    });

    $('addExperienceBtn')?.addEventListener('click', () => { addExperienceForm(); collectFormData(); updatePreview(); });
    $('addEducationBtn')?.addEventListener('click', () => { addEducationForm(); collectFormData(); updatePreview(); });
    $('addProjectBtn')?.addEventListener('click', () => { addProjectForm(); collectFormData(); updatePreview(); });

    $('validateBtn')?.addEventListener('click', validateATS);
    $('downloadPdfBtn')?.addEventListener('click', downloadPDF);
    $('exportBtn')?.addEventListener('click', exportJSON);
    $('importBtn')?.addEventListener('click', () => $('fileInput').click());
    $('fileInput')?.addEventListener('change', importJSON);

    document.addEventListener('keydown', (e) => {
        if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') { e.preventDefault(); validateATS(); }
        if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') { e.preventDefault(); exportJSON(); }
    });
}

function bindInputs(form) {
    form.querySelectorAll('input, textarea, checkbox').forEach((el) => {
        el.addEventListener('input', () => { collectFormData(); updatePreview(); });
        el.addEventListener('change', () => { collectFormData(); updatePreview(); });
    });
}

function addExperienceForm(data = {}) {
    const i = experienceCount++;
    const form = document.createElement('div');
    form.setAttribute('data-form', '');
    form.innerHTML = `
        <input type="text" id="exp_position_${i}" placeholder="Cargo *" value="${esc(data.position)}" class="form-control">
        <input type="text" id="exp_company_${i}" placeholder="Empresa *" value="${esc(data.company)}" class="form-control">
        <div class="grid-2">
            <input type="text" id="exp_start_${i}" placeholder="Início (ex: 01/2020)" value="${esc(data.start_date)}" class="form-control">
            <input type="text" id="exp_end_${i}" placeholder="Fim (ex: 12/2023)" value="${esc(data.end_date)}" class="form-control">
        </div>
        <label class="checkbox-group">
            <input type="checkbox" id="exp_current_${i}" ${data.current ? 'checked' : ''}>
            <span>Emprego atual</span>
        </label>
        <textarea id="exp_description_${i}" placeholder="Descreva com verbos de ação..." class="form-control">${esc(data.description)}</textarea>
        <button type="button" onclick="removeItem(this)" class="btn btn-danger">Remover</button>`;
    bindInputs(form);
    $('experienceList')?.appendChild(form);
}

function addEducationForm(data = {}) {
    const i = educationCount++;
    const form = document.createElement('div');
    form.setAttribute('data-form', '');
    form.innerHTML = `
        <input type="text" id="edu_degree_${i}" placeholder="Grau *" value="${esc(data.degree)}" class="form-control">
        <input type="text" id="edu_field_${i}" placeholder="Área" value="${esc(data.field)}" class="form-control">
        <input type="text" id="edu_institution_${i}" placeholder="Instituição *" value="${esc(data.institution)}" class="form-control">
        <div class="grid-2">
            <input type="text" id="edu_start_${i}" placeholder="Início" value="${esc(data.start_date)}" class="form-control">
            <input type="text" id="edu_end_${i}" placeholder="Fim" value="${esc(data.end_date)}" class="form-control">
        </div>
        <input type="text" id="edu_gpa_${i}" placeholder="Média / CR (opcional)" value="${esc(data.gpa)}" class="form-control">
        <button type="button" onclick="removeItem(this)" class="btn btn-danger">Remover</button>`;
    bindInputs(form);
    $('educationList')?.appendChild(form);
}

function addProjectForm(data = {}) {
    const i = projectCount++;
    const form = document.createElement('div');
    form.setAttribute('data-form', '');
    form.innerHTML = `
        <input type="text" id="proj_name_${i}" placeholder="Nome do Projeto" value="${esc(data.name)}" class="form-control">
        <textarea id="proj_description_${i}" placeholder="Descrição" class="form-control">${esc(data.description)}</textarea>
        <input type="text" id="proj_tech_${i}" placeholder="Tecnologias (separadas por vírgula)" value="${esc((data.technologies || []).join(', '))}" class="form-control">
        <input type="text" id="proj_url_${i}" placeholder="URL do Projeto" value="${esc(data.url)}" class="form-control">
        <button type="button" onclick="removeItem(this)" class="btn btn-danger">Remover</button>`;
    bindInputs(form);
    $('projectsList')?.appendChild(form);
}

function updatePreview() {
    const d = resumeData;
    let html = '';

    html += `
        <div class="preview-section">
            <h2 style="font-size:24px;font-weight:800;color:#1a3366;margin-bottom:6px;">${esc(d.personal_info.full_name) || 'Seu Nome'}</h2>
            <div style="font-size:11px;color:#666;">
                ${[d.personal_info.email, d.personal_info.phone, d.personal_info.location].filter(Boolean).map(esc).join('  |  ')}
            </div>
            ${[d.personal_info.linkedin, d.personal_info.website].filter(Boolean).length ? `
                <div style="font-size:11px;color:#666;margin-top:2px;">
                    ${[d.personal_info.linkedin, d.personal_info.website].filter(Boolean).map(esc).join('  |  ')}
                </div>` : ''}
        </div>`;

    if (d.summary.trim()) {
        html += `<div class="preview-section"><h3>Resumo Profissional</h3><div class="preview-text">${esc(d.summary)}</div></div>`;
    }

    if (d.experience.length) {
        html += `<div class="preview-section"><h3>Experiência Profissional</h3>`;
        d.experience.forEach((exp) => {
            let period = '';
            if(exp.start_date || exp.end_date) {
                period = exp.current ? `${esc(exp.start_date)} – Presente` : `${esc(exp.start_date)} – ${esc(exp.end_date)}`;
            }
            html += `
                <div class="preview-item">
                    <div class="preview-item-title">${esc(exp.position)}${exp.company ? ` — ${esc(exp.company)}` : ''}</div>
                    ${period ? `<div class="preview-item-subtitle">${period}</div>` : ''}
                    ${exp.description ? `<div class="preview-text">${esc(exp.description)}</div>` : ''}
                </div>`;
        });
        html += `</div>`;
    }

    if (d.education.length) {
        html += `<div class="preview-section"><h3>Formação Acadêmica</h3>`;
        d.education.forEach((edu) => {
            const degree = edu.field ? `${esc(edu.degree)} em ${esc(edu.field)}` : esc(edu.degree);
            let period = '';
            if(edu.start_date || edu.end_date) {
                period = `${esc(edu.start_date)} – ${esc(edu.end_date)}`;
            }
            html += `
                <div class="preview-item">
                    <div class="preview-item-title">${degree}${edu.institution ? ` — ${esc(edu.institution)}` : ''}</div>
                    ${period ? `<div class="preview-item-subtitle">${period}</div>` : ''}
                    ${edu.gpa ? `<div class="preview-text">Média: ${esc(edu.gpa)}</div>` : ''}
                </div>`;
        });
        html += `</div>`;
    }

    if (d.skills.length) {
        html += `<div class="preview-section"><h3>Habilidades</h3><div>${d.skills.map((s) => `<span class="skill-tag">${esc(s)}</span>`).join('')}</div></div>`;
    }

    if (d.projects.length) {
        html += `<div class="preview-section"><h3>Projetos</h3>`;
        d.projects.forEach((p) => {
            html += `
                <div class="preview-item">
                    <div class="preview-item-title">${esc(p.name)}</div>
                    ${p.description ? `<div class="preview-text">${esc(p.description)}</div>` : ''}
                    ${p.technologies.length ? `<div class="preview-item-subtitle">Tecnologias: ${p.technologies.map(esc).join(', ')}</div>` : ''}
                    ${p.url ? `<div class="preview-item-subtitle">${esc(p.url)}</div>` : ''}
                </div>`;
        });
        html += `</div>`;
    }

    $('preview').innerHTML = html || '<div class="msg-empty">Preencha o formulário para ver o preview</div>';
}

function validateATS() {
    if (!wasmReady) return alert("O motor de validação ainda não foi carregado.");
    collectFormData();

    const resultDiv = $('atsResult');
    const scoreBadge = $('atsScoreBadge');
    const statusSpan = $('atsStatus');
    const issuesDiv = $('atsIssues');
    const suggestionsDiv = $('atsSuggestions');

    try {
        const result = JSON.parse(ResumeValidator.validate(JSON.stringify(resumeData)));
        resultDiv.classList.remove('hidden');

        scoreBadge.textContent = `Score: ${result.score}`;
        scoreBadge.className = `ats-badge ${
            result.score >= 80 ? 'ats-score-good' : result.score >= 60 ? 'ats-score-warning' : 'ats-score-bad'}`;

        statusSpan.textContent = result.passed ? '✓ Aprovado para ATS' : '⚠ Precisa de melhorias';
        statusSpan.className = result.passed ? 'ats-status-pass' : 'ats-status-fail';

        issuesDiv.innerHTML = result.issues.length
            ? `<h4 style="font-size: 0.875rem; font-weight: bold; margin-bottom: 8px;">Problemas encontrados:</h4>` +
              result.issues.map((issue) => `
                <div class="ats-issue ${
                    issue.severity === 'critical' ? 'ats-issue-critical'
                    : issue.severity === 'high' ? 'ats-issue-high' : 'ats-issue-medium'}">
                    <span>•</span><span>${esc(issue.message)}</span>
                </div>`).join('')
            : '<p class="ats-status-pass">Nenhum problema encontrado. 🎉</p>';

        suggestionsDiv.innerHTML = result.suggestions.length
            ? `<h4 style="font-size: 0.875rem; font-weight: bold; margin-bottom: 8px;">Sugestões:</h4>` +
              result.suggestions.map((s) => `
                <div class="ats-suggestion">
                    <span>💡</span><span>${esc(s)}</span>
                </div>`).join('')
            : '';
    } catch (error) {
        console.error('Erro na validação:', error);
        resultDiv.classList.remove('hidden');
        scoreBadge.textContent = 'Erro';
        scoreBadge.className = 'ats-badge ats-score-bad';
        statusSpan.textContent = 'Erro ao validar';
        issuesDiv.innerHTML = `<div class="ats-issue ats-issue-critical">${esc(error.message)}</div>`;
        suggestionsDiv.innerHTML = '';
    }
}

function downloadPDF() {
    if (!wasmReady) return alert("O motor PDF ainda não foi carregado.");
    collectFormData();
    try {
        const options = JSON.stringify({
            page_size: 'a4',
            margin: 56.7,
            font_size: 10.5,
            line_height: 1.45
        });

        const pdfBytes = ResumeValidator.generate_pdf(JSON.stringify(resumeData), options);
        const blob = new Blob([pdfBytes], { type: 'application/pdf' });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        const name = (resumeData.personal_info.full_name || 'curriculo').trim().replace(/\s+/g, '_');
        a.href = url;
        a.download = `${name}_curriculo.pdf`;
        document.body.appendChild(a);
        a.click();
        a.remove();
        URL.revokeObjectURL(url);
    } catch (error) {
        console.error('Erro ao gerar PDF:', error);
        alert(`Erro ao gerar PDF: ${error.message}`);
    }
}

function importJSON(event) {
    const file = event.target.files[0];
    if (!file) return;

    const reader = new FileReader();
    reader.onload = (e) => {
        try {
            const imported = JSON.parse(e.target.result);
            if (!imported.personal_info) throw new Error('Estrutura de JSON inválida (falta personal_info)');
            resumeData = imported;
            populateForm();
            collectFormData();
            updatePreview();
            alert('Currículo importado com sucesso!');
        } catch (error) {
            alert('Erro ao importar JSON: ' + error.message);
        }
    };
    reader.readAsText(file);
    event.target.value = '';
}

function exportJSON() {
    collectFormData();
    const blob = new Blob([JSON.stringify(resumeData, null, 2)], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = 'curriculo.json';
    document.body.appendChild(a);
    a.click();
    a.remove();
    URL.revokeObjectURL(url);
}

// Inicia o app
main();