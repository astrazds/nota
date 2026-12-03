use crate::model::Note;
use crate::note_discovery::{NoteListProjection, project_note_list};
use crate::product::ProductText;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct NoteListInteraction {
    search_input: String,
    committed_search: String,
    active_tag: Option<String>,
    pinned_only: bool,
}

impl NoteListInteraction {
    pub fn search_input(&self) -> &str {
        &self.search_input
    }

    pub fn active_tag(&self) -> Option<&str> {
        self.active_tag.as_deref()
    }

    pub fn pinned_only(&self) -> bool {
        self.pinned_only
    }

    pub fn set_pinned_only(&mut self, pinned: bool) {
        self.pinned_only = pinned;
    }

    pub fn edit_search(&mut self, input: String) {
        self.search_input = input;
    }

    pub fn commit_search(&mut self) {
        self.committed_search.clone_from(&self.search_input);
    }

    pub fn select_tag(&mut self, tag: String) {
        let tag = tag.trim();
        if tag.is_empty() {
            self.active_tag = None;
        } else {
            self.active_tag = Some(tag.to_string());
        }
    }

    pub fn clear_tag(&mut self) {
        self.active_tag = None;
    }

    pub fn project_notes(&self, notes: &[Note]) -> NoteListProjection {
        let query = if self.pinned_only {
            format!("is:pinned {}", self.committed_search)
        } else {
            self.committed_search.clone()
        };
        project_note_list(notes, &query, self.active_tag())
    }

    pub fn render_model(&self, notes: &[Note]) -> NoteListRenderModel {
        let projection = self.project_notes(notes);
        let total_notes = notes.len();
        NoteListRenderModel {
            display_state: self.display_state(total_notes, &projection),
            filtered_empty_message: self.filtered_empty_message(),
            projection,
        }
    }

    pub fn display_state(
        &self,
        total_notes: usize,
        projection: &NoteListProjection,
    ) -> NoteListDisplayState {
        if total_notes == 0 {
            NoteListDisplayState::EmptyCollection
        } else if projection.rows.is_empty() && projection.has_active_filter {
            NoteListDisplayState::FilteredEmpty
        } else {
            NoteListDisplayState::Rows
        }
    }

    pub fn filtered_empty_message(&self) -> NoteListFilteredEmptyMessage {
        let search = self.trimmed_committed_search();
        let tag = self.trimmed_active_tag();

        let mut title = match (search, tag) {
            (Some(search), Some(tag)) => format!("No notes match search: {search} in #{tag}"),
            (Some(search), None) => format!("No notes match search: {search}"),
            (None, Some(tag)) => format!("No notes tagged #{tag}"),
            (None, None) => "No notes found".to_string(),
        };

        let body = if self.pinned_only {
            if search.is_none() && tag.is_none() {
                title = "No pinned notes".to_string();
            } else {
                title.push_str(" among pinned notes");
            }
            "Change the search or filters, or choose All notes."
        } else {
            match (search, tag) {
                (Some(_), Some(_)) => "Try a different search term or clear the Tag filter.",
                (Some(_), None) => "Try a different search term.",
                (None, Some(_)) => "Clear the Tag filter to return to all Notes.",
                (None, None) => "Try a different search term.",
            }
        };

        NoteListFilteredEmptyMessage { title, body }
    }

    fn trimmed_committed_search(&self) -> Option<&str> {
        let search = self.committed_search.trim();
        (!search.is_empty()).then_some(search)
    }

    fn trimmed_active_tag(&self) -> Option<&str> {
        self.active_tag
            .as_deref()
            .map(str::trim)
            .filter(|tag| !tag.is_empty())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteListDisplayState {
    EmptyCollection,
    FilteredEmpty,
    Rows,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteListFilteredEmptyMessage {
    pub title: String,
    pub body: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteListRenderModel {
    pub projection: NoteListProjection,
    pub display_state: NoteListDisplayState,
    pub filtered_empty_message: NoteListFilteredEmptyMessage,
}

impl NoteListRenderModel {
    pub fn list_copy(&self) -> ProductText {
        match self.display_state {
            NoteListDisplayState::EmptyCollection => ProductText {
                title: "No notes yet.".to_string(),
                body: String::new(),
            },
            NoteListDisplayState::FilteredEmpty => ProductText {
                title: self.filtered_empty_message.title.clone(),
                body: self.filtered_empty_message.body.to_string(),
            },
            NoteListDisplayState::Rows => ProductText {
                title: String::new(),
                body: String::new(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_filter_composes_with_committed_search_and_tag_without_changing_input() {
        let mut matching = Note::new("Release plan".into(), "Draft".into());
        matching.tags = vec!["Work".into()];
        matching.is_pinned = true;
        let mut selected = Note::new("Release checklist".into(), String::new());
        selected.tags = vec!["Work".into()];
        let mut wrong_tag = Note::new("Release party".into(), String::new());
        wrong_tag.tags = vec!["Personal".into()];
        wrong_tag.is_pinned = true;
        let mut wrong_search = Note::new("Budget".into(), String::new());
        wrong_search.tags = vec!["Work".into()];
        wrong_search.is_pinned = true;
        let selected_id = selected.id;
        let matching_id = matching.id;
        let notes = [matching, selected, wrong_tag, wrong_search];
        let mut interaction = NoteListInteraction::default();
        interaction.edit_search("title:release".into());
        interaction.commit_search();
        interaction.edit_search("still typing".into());
        interaction.select_tag("Work".into());
        interaction.set_pinned_only(true);

        let pinned = interaction.project_notes(&notes);
        assert_eq!(
            pinned.rows.iter().map(|row| row.id).collect::<Vec<_>>(),
            vec![matching_id]
        );
        assert!(pinned.has_active_filter);
        assert_eq!(interaction.search_input(), "still typing");
        assert_eq!(interaction.active_tag(), Some("Work"));

        interaction.set_pinned_only(false);
        let all = interaction.project_notes(&notes);
        assert_eq!(
            all.rows.iter().map(|row| row.id).collect::<Vec<_>>(),
            vec![matching_id, selected_id]
        );
        interaction.set_pinned_only(true);
        interaction.commit_search();
        let empty = interaction.render_model(&notes);
        assert_eq!(empty.display_state, NoteListDisplayState::FilteredEmpty);
        assert!(
            empty
                .filtered_empty_message
                .title
                .contains("among pinned notes")
        );
    }

    #[test]
    fn committed_search_and_active_tag_distinguish_filtered_empty_from_empty_collection() {
        let mut work_note = Note::new("Sprint plan".to_string(), "Draft release notes".to_string());
        work_note.tags = vec!["Work".to_string()];
        let mut personal_note = Note::new("Groceries".to_string(), "Buy apples".to_string());
        personal_note.tags = vec!["Personal".to_string()];
        let notes = vec![work_note, personal_note];

        let mut interaction = NoteListInteraction::default();

        interaction.edit_search("draft".to_string());
        let before_commit = interaction.project_notes(&notes);
        assert_eq!(before_commit.rows.len(), 2);

        interaction.commit_search();
        let after_commit = interaction.project_notes(&notes);
        assert_eq!(
            after_commit
                .rows
                .iter()
                .map(|row| row.display_title.as_str())
                .collect::<Vec<_>>(),
            vec!["Sprint plan"]
        );

        interaction.select_tag("Personal".to_string());
        let filtered_empty = interaction.project_notes(&notes);
        assert_eq!(filtered_empty.rows.len(), 0);
        assert_eq!(
            interaction.display_state(notes.len(), &filtered_empty),
            NoteListDisplayState::FilteredEmpty
        );

        interaction.clear_tag();
        let tag_cleared = interaction.project_notes(&notes);
        assert_eq!(tag_cleared.rows.len(), 1);

        let empty_collection = interaction.project_notes(&[]);
        assert_eq!(
            interaction.display_state(0, &empty_collection),
            NoteListDisplayState::EmptyCollection
        );
    }

    #[test]
    fn active_search_and_tag_filters_explain_filtered_empty_state() {
        let mut interaction = NoteListInteraction::default();
        interaction.edit_search("launch".to_string());
        interaction.commit_search();
        interaction.select_tag("Personal".to_string());
        assert_eq!(
            interaction.filtered_empty_message(),
            NoteListFilteredEmptyMessage {
                title: "No notes match search: launch in #Personal".to_string(),
                body: "Try a different search term or clear the Tag filter.",
            }
        );

        let empty_collection = interaction.project_notes(&[]);
        assert_eq!(
            interaction.display_state(0, &empty_collection),
            NoteListDisplayState::EmptyCollection
        );
    }

    #[test]
    fn list_copy_names_the_empty_collection_and_the_filter_that_hides_every_note() {
        let notes = vec![Note::new("Groceries".to_string(), "Buy apples".to_string())];
        let mut interaction = NoteListInteraction::default();

        let empty = interaction.render_model(&[]).list_copy();
        assert_eq!(empty.title, "No notes yet.");
        assert_eq!(empty.body, "");

        let rows = interaction.render_model(&notes).list_copy();
        assert_eq!(rows.title, "");
        assert_eq!(rows.body, "");

        interaction.select_tag("Work".to_string());
        let filtered = interaction.render_model(&notes).list_copy();
        assert_eq!(filtered.title, "No notes tagged #Work");
        assert_eq!(
            filtered.body,
            "Clear the Tag filter to return to all Notes."
        );
    }

    #[test]
    fn render_model_returns_rows_display_state_and_empty_copy_together() {
        let mut launch = Note::new("Launch Plan".to_string(), "Ship the release".to_string());
        launch.tags = vec!["Work".to_string()];
        let mut personal = Note::new("Personal".to_string(), "Call home".to_string());
        personal.tags = vec!["Personal".to_string()];
        let notes = vec![launch, personal];

        let mut interaction = NoteListInteraction::default();
        interaction.edit_search("launch".to_string());
        interaction.commit_search();
        interaction.select_tag("Personal".to_string());

        let model = interaction.render_model(&notes);

        assert!(model.projection.rows.is_empty());
        assert_eq!(model.display_state, NoteListDisplayState::FilteredEmpty);
        assert_eq!(
            model.filtered_empty_message,
            NoteListFilteredEmptyMessage {
                title: "No notes match search: launch in #Personal".to_string(),
                body: "Try a different search term or clear the Tag filter.",
            }
        );
    }
}
