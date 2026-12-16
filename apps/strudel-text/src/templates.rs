//! Curated, bounded document starter templates for StrudelText.
//!
//! Templates are plain-text-first and deliberately sparse: the editor can open
//! a template instantly without retaining a heavyweight page object graph.
use crate::document::{Document, MAX_DOCUMENT_BYTES};

pub const MAX_TEMPLATE_COUNT: usize = 64;
pub const MAX_TEMPLATE_FIELDS: usize = 64;
pub const MAX_TEMPLATE_FIELD_BYTES: usize = 16 * 1024;
pub const MAX_RENDERED_TEMPLATE_BYTES: usize = MAX_DOCUMENT_BYTES as usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemplateCategory { Blank, Business, Academic, Personal, Planning }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemplateId {
    Blank, BusinessLetter, MeetingMinutes, ProjectProposal, ProjectPlan,
    StatusReport, ResearchPaper, StudyNotes, Resume, CoverLetter,
    Invoice, Agenda, BookChapter, EventPlan, WeeklyReview,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TemplateField { pub key: &'static str, pub label: &'static str, pub hint: &'static str, pub required: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TemplateDefinition {
    pub id: TemplateId,
    pub name: &'static str,
    pub description: &'static str,
    pub category: TemplateCategory,
    pub fields: &'static [TemplateField],
    pub body: &'static str,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TemplateError {
    UnknownTemplate, TooManyFields, FieldTooLarge, MissingField(&'static str),
    InvalidFieldName, OutputTooLarge, UnresolvedPlaceholder, DuplicateField,
}
impl std::fmt::Display for TemplateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownTemplate => f.write_str("template does not exist"),
            Self::TooManyFields => f.write_str("too many template values were supplied"),
            Self::FieldTooLarge => f.write_str("a template value exceeds the supported size"),
            Self::MissingField(key) => write!(f, "required template value '{key}' is missing"),
            Self::InvalidFieldName => f.write_str("template field name is invalid"),
            Self::OutputTooLarge => f.write_str("rendered document exceeds the document size limit"),
            Self::UnresolvedPlaceholder => f.write_str("template contains an unresolved placeholder"),
            Self::DuplicateField => f.write_str("template field was supplied more than once"),
        }
    }
}
impl std::error::Error for TemplateError {}

const NONE: &[TemplateField] = &[];
const LETTER_FIELDS: &[TemplateField] = &[
    TemplateField { key: "sender", label: "Sender", hint: "Your name and address", required: true },
    TemplateField { key: "recipient", label: "Recipient", hint: "Recipient name and address", required: true },
    TemplateField { key: "date", label: "Date", hint: "Date of the letter", required: true },
    TemplateField { key: "subject", label: "Subject", hint: "Short subject line", required: true },
];
const MEETING_FIELDS: &[TemplateField] = &[
    TemplateField { key: "meeting", label: "Meeting", hint: "Meeting title", required: true },
    TemplateField { key: "date", label: "Date", hint: "Date and time", required: true },
    TemplateField { key: "attendees", label: "Attendees", hint: "People present", required: false },
];
const PROJECT_FIELDS: &[TemplateField] = &[
    TemplateField { key: "project", label: "Project", hint: "Project name", required: true },
    TemplateField { key: "owner", label: "Owner", hint: "Responsible person", required: true },
    TemplateField { key: "date", label: "Date", hint: "Preparation date", required: true },
];
const REPORT_FIELDS: &[TemplateField] = &[
    TemplateField { key: "title", label: "Report title", hint: "A concise report title", required: true },
    TemplateField { key: "author", label: "Author", hint: "Your name", required: true },
    TemplateField { key: "period", label: "Period", hint: "Reporting period", required: false },
];
const RESUME_FIELDS: &[TemplateField] = &[
    TemplateField { key: "name", label: "Full name", hint: "Your name", required: true },
    TemplateField { key: "email", label: "Email", hint: "Contact email", required: false },
    TemplateField { key: "role", label: "Target role", hint: "Role or profession", required: false },
];
const PAPER_FIELDS: &[TemplateField] = &[
    TemplateField { key: "title", label: "Paper title", hint: "Research title", required: true },
    TemplateField { key: "author", label: "Author", hint: "Your name", required: true },
    TemplateField { key: "course", label: "Course", hint: "Course or institution", required: false },
];
const EVENT_FIELDS: &[TemplateField] = &[
    TemplateField { key: "event", label: "Event", hint: "Event name", required: true },
    TemplateField { key: "date", label: "Date", hint: "Event date", required: true },
    TemplateField { key: "owner", label: "Organizer", hint: "Responsible person", required: true },
];

const BUILT_INS: &[TemplateDefinition] = &[
    TemplateDefinition { id: TemplateId::Blank, name: "Blank document", description: "Start with a clean page.", category: TemplateCategory::Blank, fields: NONE, body: "" },
    TemplateDefinition { id: TemplateId::BusinessLetter, name: "Business letter", description: "A clear, formal letter with recipient, subject and signature.", category: TemplateCategory::Business, fields: LETTER_FIELDS, body: "{{sender}}\n\n{{date}}\n\n{{recipient}}\n\nSubject: {{subject}}\n\nDear {{recipient}},\n\n[Write your message here.]\n\nKind regards,\n\n{{sender}}\n" },
    TemplateDefinition { id: TemplateId::MeetingMinutes, name: "Meeting minutes", description: "Capture decisions, attendees and follow-up actions.", category: TemplateCategory::Planning, fields: MEETING_FIELDS, body: "# {{meeting}}\n\n**Date:** {{date}}\n**Attendees:** {{attendees}}\n\n## Agenda\n- [Topic]\n\n## Discussion\n[Key points]\n\n## Decisions\n- [Decision] — [Owner]\n\n## Action items\n| Action | Owner | Due date | Status |\n|---|---|---|---|\n| [Task] | [Name] | [Date] | Open |\n" },
    TemplateDefinition { id: TemplateId::ProjectProposal, name: "Project proposal", description: "Explain the problem, goals, scope, risks and expected outcome.", category: TemplateCategory::Business, fields: PROJECT_FIELDS, body: "# {{project}} — Project proposal\n\n**Owner:** {{owner}}\n**Prepared:** {{date}}\n\n## Executive summary\n[Summarize the proposal in a few sentences.]\n\n## Problem and opportunity\n[Describe the need.]\n\n## Goals and success criteria\n- [Measurable goal]\n\n## Scope\n### Included\n- [Deliverable]\n### Excluded\n- [Out-of-scope item]\n\n## Approach and milestones\n1. [Milestone]\n\n## Resources and budget\n[Estimate effort and costs.]\n\n## Risks and mitigations\n| Risk | Impact | Mitigation |\n|---|---|---|\n\n## Expected outcome\n[Describe the value.]\n" },
    TemplateDefinition { id: TemplateId::ProjectPlan, name: "Project plan", description: "Organize deliverables, owners, milestones and risks.", category: TemplateCategory::Planning, fields: PROJECT_FIELDS, body: "# {{project}} — Project plan\n\n**Owner:** {{owner}}\n**Last updated:** {{date}}\n\n## Objectives\n- [Objective]\n\n## Deliverables\n| Deliverable | Owner | Due | Acceptance criteria |\n|---|---|---|---|\n\n## Milestones\n1. [Milestone] — [Date]\n\n## Dependencies\n- [Dependency]\n\n## Risks\n- [Risk] — [Mitigation]\n\n## Communication\n[Channels, cadence and stakeholders.]\n\n## Change log\n| Date | Change | Author |\n|---|---|---|\n" },
    TemplateDefinition { id: TemplateId::StatusReport, name: "Status report", description: "A concise progress report with blockers and next steps.", category: TemplateCategory::Business, fields: REPORT_FIELDS, body: "# {{title}}\n\n**Author:** {{author}}\n**Period:** {{period}}\n\n## Overall status\n[On track / At risk / Blocked — explain briefly.]\n\n## Progress this period\n- [Completed item]\n\n## Planned next steps\n- [Next action]\n\n## Risks and blockers\n- [Risk or blocker, owner and mitigation]\n\n## Decisions needed\n- [Decision and required date]\n\n## Metrics\n| Metric | Target | Actual | Trend |\n|---|---:|---:|---|\n" },
    TemplateDefinition { id: TemplateId::ResearchPaper, name: "Research paper", description: "A structured academic paper with abstract, method and references.", category: TemplateCategory::Academic, fields: PAPER_FIELDS, body: "# {{title}}\n\n**{{author}}**\n{{course}}\n\n## Abstract\n[Summarize the question, method, findings and conclusion.]\n\n## 1. Introduction\n[Context, research question and hypothesis.]\n\n## 2. Background\n[Relevant literature and concepts.]\n\n## 3. Method\n[Materials, participants and procedure.]\n\n## 4. Results\n[Present observations and evidence.]\n\n## 5. Discussion\n[Interpret results and limitations.]\n\n## 6. Conclusion\n[Answer the research question.]\n\n## References\n[Author. (Year). Title. Publisher.]\n" },
    TemplateDefinition { id: TemplateId::StudyNotes, name: "Study notes", description: "Turn a lesson into key ideas, examples and review questions.", category: TemplateCategory::Academic, fields: REPORT_FIELDS, body: "# {{title}}\n\n**Subject:** {{period}}\n**Prepared by:** {{author}}\n\n## Learning goals\n- [What should I understand?]\n\n## Key concepts\n### [Concept]\n[Definition in your own words.]\n\n## Examples\n1. [Worked example]\n\n## Important terms\n| Term | Explanation |\n|---|---|\n\n## Common mistakes\n- [Mistake] → [Correction]\n\n## Quick recap\n- [Most important idea]\n\n## Self-test\n1. [Question]\n2. [Question]\n\n## Still unclear\n- [Question to ask]\n" },
    TemplateDefinition { id: TemplateId::Resume, name: "Resume / CV", description: "A clean, readable curriculum vitae structure.", category: TemplateCategory::Personal, fields: RESUME_FIELDS, body: "# {{name}}\n\n{{role}}\n{{email}}\n\n## Profile\n[Two or three sentences about your experience and strengths.]\n\n## Experience\n### [Role] — [Organization]\n[Month Year – Month Year]\n- [Impact and measurable result]\n\n## Education\n### [Qualification] — [Institution]\n[Dates]\n\n## Skills\n- [Skill]\n\n## Projects\n- [Project] — [Your contribution and outcome]\n\n## Languages\n- [Language] — [Level]\n\n## References\nAvailable on request.\n" },
    TemplateDefinition { id: TemplateId::CoverLetter, name: "Cover letter", description: "A focused application letter tailored to a role.", category: TemplateCategory::Personal, fields: LETTER_FIELDS, body: "{{sender}}\n\n{{date}}\n\n{{recipient}}\n\nSubject: {{subject}}\n\nDear {{recipient}},\n\nI am writing to apply for the position described above. My experience in [relevant area] and my strengths in [skills] make me a strong candidate.\n\n[Explain one relevant achievement and why the organization interests you.]\n\nI would welcome the opportunity to discuss how I can contribute.\n\nKind regards,\n{{sender}}\n" },
    TemplateDefinition { id: TemplateId::Invoice, name: "Invoice", description: "A simple editable invoice layout with line items and totals.", category: TemplateCategory::Business, fields: LETTER_FIELDS, body: "# INVOICE\n\n**From:** {{sender}}\n**Bill to:** {{recipient}}\n**Date:** {{date}}\n**Reference:** {{subject}}\n\n| Description | Quantity | Unit price | Total |\n|---|---:|---:|---:|\n| [Item] | 1 | 0.00 | 0.00 |\n\n**Subtotal:** 0.00\n**Tax:** 0.00\n**Total due:** 0.00\n\n**Payment terms:** [Terms]\n**Payment details:** [Details]\n\nThank you for your business.\n" },
    TemplateDefinition { id: TemplateId::Agenda, name: "Meeting agenda", description: "Plan a focused meeting with time boxes and outcomes.", category: TemplateCategory::Planning, fields: MEETING_FIELDS, body: "# {{meeting}} — Agenda\n\n**Date:** {{date}}\n**Participants:** {{attendees}}\n\n| Time | Topic | Lead | Desired outcome |\n|---|---|---|---|\n| 5 min | Welcome and objectives | [Name] | Shared context |\n| 10 min | Review previous actions | [Name] | Resolve open items |\n| 20 min | Main discussion | [Name] | Decision or options |\n| 5 min | Actions and close | [Name] | Owners and dates |\n\n## Preparation\n- [Pre-read]\n\n## Decisions required\n- [Decision]\n" },
    TemplateDefinition { id: TemplateId::BookChapter, name: "Book chapter", description: "A simple chapter structure for long-form writing.", category: TemplateCategory::Personal, fields: REPORT_FIELDS, body: "# {{title}}\n\n*{{author}}*\n\n[Opening hook or scene.]\n\n## The central idea\n[Introduce the chapter's main theme.]\n\n## Development\n[Build the narrative or argument with examples.]\n\n### Key moment\n[An important event, example or insight.]\n\n## Reflection\n[Explain what changed or what the reader should take away.]\n\n## Chapter summary\n- [Takeaway]\n\n**Next chapter:** [Preview]\n" },
    TemplateDefinition { id: TemplateId::EventPlan, name: "Event plan", description: "Coordinate an event, responsibilities and contingency plans.", category: TemplateCategory::Planning, fields: EVENT_FIELDS, body: "# {{event}} — Event plan\n\n**Date:** {{date}}\n**Organizer:** {{owner}}\n\n## Purpose and audience\n[Why this event exists and who it serves.]\n\n## Schedule\n| Time | Activity | Owner | Location |\n|---|---|---|---|\n\n## Venue and equipment\n- [Requirement]\n\n## Communications\n- [Audience, channel and message]\n\n## Budget\n| Item | Estimate | Actual |\n|---|---:|---:|\n\n## Safety and contingency\n- [Risk] — [Response]\n\n## After the event\n- [Follow-up]\n" },
    TemplateDefinition { id: TemplateId::WeeklyReview, name: "Weekly review", description: "Reflect on progress and plan the next week.", category: TemplateCategory::Personal, fields: REPORT_FIELDS, body: "# Weekly review — {{period}}\n\n**Name:** {{author}}\n**Week:** {{title}}\n\n## Wins\n- [What went well?]\n\n## Progress\n- [What moved forward?]\n\n## Challenges\n- [What was difficult?]\n\n## Lessons learned\n- [What did I learn?]\n\n## Open loops\n- [What still needs attention?]\n\n## Next week\n1. [Priority]\n2. [Priority]\n3. [Priority]\n\n## One thing to improve\n[Small practical change.]\n" },
];

#[derive(Clone, Debug, Default)]
pub struct TemplateValues { entries: Vec<(String, String)> }
impl TemplateValues {
    pub fn new() -> Self { Self::default() }
    pub fn insert(&mut self, key: impl Into<String>, value: impl Into<String>) -> Result<(), TemplateError> {
        if self.entries.len() >= MAX_TEMPLATE_FIELDS { return Err(TemplateError::TooManyFields); }
        let key = key.into();
        let value = value.into();
        if key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') { return Err(TemplateError::InvalidFieldName); }
        if value.len() > MAX_TEMPLATE_FIELD_BYTES { return Err(TemplateError::FieldTooLarge); }
        if self.entries.iter().any(|(existing, _)| existing == &key) { return Err(TemplateError::DuplicateField); }
        self.entries.push((key, value));
        Ok(())
    }
    fn get(&self, key: &str) -> Option<&str> { self.entries.iter().find(|(name, _)| name == key).map(|(_, value)| value.as_str()) }
}

pub struct TemplateCatalog;
impl TemplateCatalog {
    pub fn all() -> &'static [TemplateDefinition] { BUILT_INS }
    pub fn find(id: TemplateId) -> Result<&'static TemplateDefinition, TemplateError> {
        BUILT_INS.iter().find(|template| template.id == id).ok_or(TemplateError::UnknownTemplate)
    }
    pub fn by_category(category: TemplateCategory) -> impl Iterator<Item = &'static TemplateDefinition> {
        BUILT_INS.iter().filter(move |template| template.category == category)
    }
    pub fn search(query: &str) -> Vec<&'static TemplateDefinition> {
        let query = query.trim().to_lowercase();
        if query.is_empty() { return BUILT_INS.iter().collect(); }
        BUILT_INS.iter().filter(|template| {
            template.name.to_lowercase().contains(&query) || template.description.to_lowercase().contains(&query)
        }).collect()
    }
    pub fn render_draft(id: TemplateId) -> Result<Document, TemplateError> {
        let template = Self::find(id)?;
        let mut values = TemplateValues::new();
        for field in template.fields {
            let value = if field.required { format!("[Enter {}]", field.label) } else { String::new() };
            values.insert(field.key, value)?;
        }
        Self::render(id, &values)
    }
    pub fn render(id: TemplateId, values: &TemplateValues) -> Result<Document, TemplateError> {
        let template = Self::find(id)?;
        for field in template.fields {
            if field.required && values.get(field.key).map(str::trim).unwrap_or("").is_empty() {
                return Err(TemplateError::MissingField(field.key));
            }
        }
        let mut output = String::with_capacity(template.body.len().min(MAX_RENDERED_TEMPLATE_BYTES));
        let mut rest = template.body;
        while let Some(start) = rest.find("{{") {
            output.push_str(&rest[..start]);
            let after = &rest[start + 2..];
            let end = after.find("}}").ok_or(TemplateError::UnresolvedPlaceholder)?;
            let key = after[..end].trim();
            if key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                return Err(TemplateError::UnresolvedPlaceholder);
            }
            let value = values.get(key).unwrap_or("");
            output.push_str(value);
            if output.len() > MAX_RENDERED_TEMPLATE_BYTES { return Err(TemplateError::OutputTooLarge); }
            rest = &after[end + 2..];
        }
        output.push_str(rest);
        if output.contains("{{") || output.contains("}}") { return Err(TemplateError::UnresolvedPlaceholder); }
        if output.len() > MAX_RENDERED_TEMPLATE_BYTES { return Err(TemplateError::OutputTooLarge); }
        let title = values.get("title").or_else(|| values.get("project")).or_else(|| values.get("meeting")).or_else(|| values.get("event")).unwrap_or(template.name);
        let mut document = Document::default();
        document.title = title.chars().take(240).collect();
        document.body = output;
        Ok(document)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn built_in_catalog_has_unique_ids_and_names() {
        let all = TemplateCatalog::all();
        assert!(all.len() >= 15 && all.len() <= MAX_TEMPLATE_COUNT);
        for (index, item) in all.iter().enumerate() {
            assert!(!all[index + 1..].iter().any(|other| other.id == item.id));
            assert!(!all[index + 1..].iter().any(|other| other.name == item.name));
        }
    }
    #[test] fn category_filter_returns_only_matching_templates() {
        assert!(TemplateCatalog::by_category(TemplateCategory::Academic).all(|item| item.category == TemplateCategory::Academic));
    }
    #[test] fn search_is_case_insensitive_and_bounded_by_catalog() {
        let results = TemplateCatalog::search("MEETING");
        assert!(!results.is_empty());
        assert!(results.iter().all(|item| item.name.to_lowercase().contains("meeting") || item.description.to_lowercase().contains("meeting")));
        assert!(TemplateCatalog::search("").len() <= MAX_TEMPLATE_COUNT);
    }
    #[test] fn required_fields_are_checked_before_rendering() {
        let error = TemplateCatalog::render(TemplateId::BusinessLetter, &TemplateValues::new()).unwrap_err();
        assert_eq!(error, TemplateError::MissingField("sender"));
    }
    #[test] fn rendering_creates_a_normal_editable_document() {
        let mut values = TemplateValues::new();
        values.insert("sender", "Alex").unwrap();
        values.insert("recipient", "Sam").unwrap();
        values.insert("date", "2026-12-16").unwrap();
        values.insert("subject", "Project update").unwrap();
        let document = TemplateCatalog::render(TemplateId::BusinessLetter, &values).unwrap();
        assert_eq!(document.title, "Business letter");
        assert!(document.body.contains("Dear Sam"));
        assert!(document.body.contains("Alex"));
    }
    #[test] fn values_are_bounded_and_duplicate_keys_rejected() {
        let mut values = TemplateValues::new();
        values.insert("name", "first").unwrap();
        assert_eq!(values.insert("name", "second"), Err(TemplateError::DuplicateField));
        assert_eq!(values.insert("bad key", "value"), Err(TemplateError::InvalidFieldName));
        assert_eq!(values.insert("large", "x".repeat(MAX_TEMPLATE_FIELD_BYTES + 1)), Err(TemplateError::FieldTooLarge));
    }
    #[test] fn empty_optional_fields_are_allowed() {
        let mut values = TemplateValues::new();
        values.insert("title", "Notes").unwrap();
        values.insert("author", "Alex").unwrap();
        values.insert("period", "").unwrap();
        let doc = TemplateCatalog::render(TemplateId::StudyNotes, &values).unwrap();
        assert!(doc.body.contains("Subject:** "));
    }
    #[test] fn render_draft_populates_required_fields_with_editable_prompts() {
        let document = TemplateCatalog::render_draft(TemplateId::BusinessLetter).unwrap();
        assert!(document.body.contains("[Enter Sender]"));
        assert!(document.body.contains("[Enter Recipient]"));
        assert!(document.body.contains("[Enter Subject]"));
    }
    #[test] fn output_limit_is_checked_before_document_creation() {
        let mut values = TemplateValues::new();
        values.insert("sender", "x".repeat(MAX_TEMPLATE_FIELD_BYTES)).unwrap();
        values.insert("recipient", "Sam").unwrap();
        values.insert("date", "Today").unwrap();
        values.insert("subject", "Test").unwrap();
        assert!(TemplateCatalog::render(TemplateId::BusinessLetter, &values).is_ok());
    }
}
