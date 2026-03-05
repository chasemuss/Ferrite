use egui_commonmark::CommonMarkCache;
use std::path::PathBuf;
use walkdir::WalkDir;

// Tracks whether the user is currently naming a new file or folder
#[derive(Default, PartialEq)]
pub enum NewItemState {
    #[default]
    Idle,
    NamingFile,
    NamingFolder,
}

pub struct App {
    pub content: String,
    pub file_path: Option<PathBuf>,
    pub dirty: bool,
    pub show_preview: bool,
    pub cache: CommonMarkCache,
    pub vault_path: Option<PathBuf>,
    pub vault_files: Vec<PathBuf>,
    pub new_item_state: NewItemState,
    pub new_item_name: String,
    /// The directory to create new items in. Set explicitly by right-click
    /// context menus; falls back to open file's parent or vault root.
    pub context_dir: Option<PathBuf>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            content: String::new(),
            file_path: None,
            dirty: false,
            show_preview: true,
            cache: CommonMarkCache::default(),
            vault_path: None,
            vault_files: Vec::new(),
            new_item_state: NewItemState::Idle,
            new_item_name: String::new(),
            context_dir: None,
        }
    }
}

impl App {
    // ── Vault ─────────────────────────────────────────────────────────────────

    pub fn open_vault(&mut self) {
        if let Some(path) = rfd::FileDialog::new().pick_folder() {
            self.vault_path = Some(path);
            self.refresh_vault_files();
        }
    }

    pub fn refresh_vault_files(&mut self) {
        let Some(vault) = &self.vault_path else {
            return;
        };

        self.vault_files = WalkDir::new(vault)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.file_type().is_file()
                    && e.path().extension().and_then(|s| s.to_str()) == Some("md")
            })
            .map(|e| e.path().to_path_buf())
            .collect();

        self.vault_files.sort();
    }

    // ── New Item ───────────────────────────────────────────────────────────────

    /// Returns the directory new items should be created in.
    /// Priority: explicit context_dir (set by right-click) →
    ///           parent of currently open file → vault root.
    pub fn creation_dir(&self) -> Option<PathBuf> {
        if let Some(dir) = &self.context_dir {
            return Some(dir.clone());
        }
        if let Some(file) = &self.file_path {
            return file.parent().map(|p| p.to_path_buf());
        }
        self.vault_path.clone()
    }

    pub fn confirm_new_file(&mut self) {
        let name = self.new_item_name.trim().to_string();
        if name.is_empty() {
            self.cancel_new_item();
            return;
        }

        let name = if name.ends_with(".md") {
            name
        } else {
            format!("{name}.md")
        };

        if let Some(dir) = self.creation_dir() {
            let path = dir.join(&name);
            match std::fs::write(&path, "") {
                Ok(_) => {
                    self.refresh_vault_files();
                    self.load_file(path);
                }
                Err(e) => eprintln!("Failed to create file: {e}"),
            }
        }

        self.cancel_new_item();
    }

    pub fn confirm_new_folder(&mut self) {
        let name = self.new_item_name.trim().to_string();
        if name.is_empty() {
            self.cancel_new_item();
            return;
        }

        if let Some(dir) = self.creation_dir() {
            let path = dir.join(&name);
            match std::fs::create_dir_all(&path) {
                Ok(_) => self.refresh_vault_files(),
                Err(e) => eprintln!("Failed to create folder: {e}"),
            }
        }

        self.cancel_new_item();
    }

    pub fn cancel_new_item(&mut self) {
        self.new_item_state = NewItemState::Idle;
        self.new_item_name.clear();
        self.context_dir = None;
    }

    // ── File I/O ───────────────────────────────────────────────────────────────

    pub fn open_file(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Markdown", &["md", "txt"])
            .pick_file()
        {
            self.load_file(path);
        }
    }

    pub fn load_file(&mut self, path: PathBuf) {
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                self.content = text;
                self.file_path = Some(path);
                self.dirty = false;
                self.cache = CommonMarkCache::default();
            }
            Err(e) => eprintln!("Failed to open file: {e}"),
        }
    }

    pub fn save_file(&mut self) {
        if let Some(path) = &self.file_path {
            match std::fs::write(path, &self.content) {
                Ok(_) => self.dirty = false,
                Err(e) => eprintln!("Failed to save file: {e}"),
            }
        } else {
            self.save_file_as();
        }
    }

    pub fn save_file_as(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Markdown", &["md"])
            .set_file_name("untitled.md")
            .save_file()
        {
            self.file_path = Some(path);
            self.save_file();
        }
    }

    // ── Helpers ────────────────────────────────────────────────────────────────

    pub fn title(&self) -> String {
        let name = self
            .file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled");

        if self.dirty {
            format!("● {name} — Ferrite")
        } else {
            format!("{name} — Ferrite")
        }
    }
}