use paus_core::{Document, DocumentId, Workspace};

fn document(path: &str) -> Document {
    Document {
        id: DocumentId::new(1),
        path: path.into(),
        text: String::new(),
        dirty: false,
    }
}

#[test]
fn workspace_keeps_opened_documents() {
    let mut workspace = Workspace::new();
    workspace.open_document(document("main.rs"));

    assert_eq!(workspace.items().len(), 1);
}

#[test]
fn workspace_starts_empty() {
    assert!(Workspace::new().items().is_empty());
}
