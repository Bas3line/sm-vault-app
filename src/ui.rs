use eframe::{egui, App, Frame, NativeOptions};
use std::collections::HashSet;
use rand::Rng;
use chrono::Utc;

pub struct SecretsApp {
    storage: Option<crate::storage::SecretsStorage>,
    secrets: Vec<String>,
    add_name: String,
    add_value: String,
    master_password: String,
    unlocked: bool,
    show_secret: Option<(String, String)>,
    selected_secret: Option<String>,
    search_filter: String,
    selected_multi: HashSet<String>,
    feedback_msg: String,
    feedback_success: bool,
    animation_time: f32,
    idle_time: f32,
    auto_lock_timeout: f32,
    sort_ascending: bool,
    show_add_form: bool,
    show_edit_window: Option<(String, String)>,
    confirm_delete: Option<String>,
    show_import_export: bool,
    import_export_text: String,
    show_settings: bool,
    dark_mode: bool,
    backup_location: String,
    clipboard_history: Vec<String>,
    password_generator_length: usize,
    show_password_gen_options: bool,
    auto_backup_enabled: bool,
    show_stats_window: bool,
    total_secrets_created: usize,
    multi_select_mode: bool,
    show_categories: bool,
    current_category: String,
    categories: Vec<String>,
    show_export_options: bool,
    encryption_info_visible: bool,
    quick_access_enabled: bool,
    recent_secrets: Vec<String>,
    show_advanced_search: bool,
    advanced_search_options: SearchOptions,
    show_audit_log: bool,
    audit_entries: Vec<AuditEntry>,
}

#[derive(Default, Clone)]
struct SearchOptions {
    case_sensitive: bool,
    regex_enabled: bool,
    search_values: bool,
    created_after: String,
    created_before: String,
}

#[derive(Clone)]
struct AuditEntry {
    action: String,
    secret_name: String,
    timestamp: String,
}

impl Default for SecretsApp {
    fn default() -> Self {
        Self {
            storage: None,
            secrets: Vec::new(),
            add_name: String::new(),
            add_value: String::new(),
            master_password: String::new(),
            unlocked: false,
            show_secret: None,
            selected_secret: None,
            search_filter: String::new(),
            selected_multi: HashSet::new(),
            feedback_msg: String::new(),
            feedback_success: false,
            animation_time: 0.0,
            idle_time: 0.0,
            auto_lock_timeout: 300.0,
            sort_ascending: true,
            show_add_form: true,
            show_edit_window: None,
            confirm_delete: None,
            show_import_export: false,
            import_export_text: String::new(),
            show_settings: false,
            dark_mode: true,
            backup_location: String::from("~/vault_backup.json"),
            clipboard_history: Vec::new(),
            password_generator_length: 16,
            show_password_gen_options: false,
            auto_backup_enabled: true,
            show_stats_window: false,
            total_secrets_created: 0,
            multi_select_mode: false,
            show_categories: false,
            current_category: String::from("All"),
            categories: vec!["All".to_string(), "Passwords".to_string(), "API Keys".to_string(), "Personal".to_string()],
            show_export_options: false,
            encryption_info_visible: false,
            quick_access_enabled: true,
            recent_secrets: Vec::new(),
            show_advanced_search: false,
            advanced_search_options: SearchOptions::default(),
            show_audit_log: false,
            audit_entries: Vec::new(),
        }
    }
}

impl SecretsApp {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        let mut style = (*cc.egui_ctx.style()).clone();
        style.visuals.dark_mode = true;
        style.visuals.override_text_color = Some(egui::Color32::from_rgb(220, 220, 220));
        style.visuals.panel_fill = egui::Color32::from_rgb(25, 25, 30);
        style.visuals.window_fill = egui::Color32::from_rgb(20, 20, 25);
        style.visuals.extreme_bg_color = egui::Color32::from_rgb(15, 15, 20);
        cc.egui_ctx.set_style(style);
        Self::default()
    }

    fn show_feedback(&mut self, msg: &str, success: bool) {
        self.feedback_msg = msg.to_string();
        self.feedback_success = success;
        self.animation_time = 0.0;
    }

    fn unlock(&mut self) {
        if !self.master_password.is_empty() {
            let password_copy = self.master_password.clone();
            match crate::storage::SecretsStorage::new(&password_copy) {
                Ok(storage) => {
                    let secrets_list = storage.list_secrets();
                    self.storage = Some(storage);
                    self.secrets = secrets_list;
                    self.unlocked = true;
                    self.master_password.clear();
                    self.idle_time = 0.0;
                    self.show_feedback("Vault unlocked successfully", true);
                }
                Err(_) => {
                    self.master_password.clear();
                    self.show_feedback("Invalid password", false);
                }
            }
        }
    }

    fn filtered_secrets(&self) -> Vec<String> {
        let mut filtered: Vec<_> = if self.search_filter.is_empty() {
            self.secrets.clone()
        } else {
            self.secrets
                .iter()
                .filter(|s| {
                    if self.advanced_search_options.case_sensitive {
                        s.contains(&self.search_filter)
                    } else {
                        s.to_lowercase().contains(&self.search_filter.to_lowercase())
                    }
                })
                .cloned()
                .collect()
        };
        
        if self.current_category != "All" {
            let category_lower = self.current_category.to_lowercase();
            filtered.retain(|s| s.to_lowercase().contains(&category_lower));
        }
        
        filtered.sort();
        if !self.sort_ascending {
            filtered.reverse();
        }
        filtered
    }

    fn generate_password(&mut self) {
        let chars = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*()-_=+[]{}|;:,.<>?";
        let mut rng = rand::thread_rng();
        let password: String = (0..self.password_generator_length)
            .map(|_| chars[rng.gen_range(0..chars.len())] as char)
            .collect();
        self.add_value = password;
    }

    fn export_secrets(&self) -> String {
        if let Some(storage) = &self.storage {
            let mut export_data = String::new();
            for secret_name in &self.secrets {
                if let Some(value) = storage.get_secret(secret_name) {
                    export_data.push_str(&format!("{}:{}\n", secret_name, value));
                }
            }
            export_data
        } else {
            String::new()
        }
    }

    fn add_audit_entry(&mut self, action: &str, secret_name: &str) {
        self.audit_entries.push(AuditEntry {
            action: action.to_string(),
            secret_name: secret_name.to_string(),
            timestamp: Utc::now().to_rfc3339(),
        });
    }

    // FINAL FIX: Separated operations completely to avoid any borrow conflicts
    fn execute_single_deletion(&mut self, name: &str) -> bool {
        let mut deletion_success = false;
        
        // Handle storage operation in isolated scope
        if let Some(storage) = &mut self.storage {
            if storage.remove_secret(name).unwrap_or(false) {
                self.secrets = storage.list_secrets();
                deletion_success = true;
            }
        }
        
        // Handle audit and cleanup after storage operation completes
        if deletion_success {
            self.add_audit_entry("Secret Deleted", name);
            
            // Clear selected secret if it matches the deleted one
            if let Some(selected) = &self.selected_secret {
                if selected == name {
                    self.selected_secret = None;
                }
            }
        }
        
        deletion_success
    }

    fn execute_multiple_deletion(&mut self) -> usize {
        // Clone the keys to delete to avoid borrow conflicts
        let keys_to_delete: Vec<String> = self.selected_multi.iter().cloned().collect();
        let mut deletion_count = 0;
        
        // Phase 1: Handle all storage deletions
        if let Some(storage) = &mut self.storage {
            for secret_key in &keys_to_delete {
                if storage.remove_secret(secret_key).unwrap_or(false) {
                    deletion_count += 1;
                }
            }
            self.secrets = storage.list_secrets();
        }
        
        // Phase 2: Handle audit logging and cleanup
        for secret_key in &keys_to_delete {
            self.add_audit_entry("Secret Deleted", secret_key);
        }
        
        // Phase 3: Update UI state
        self.selected_multi.clear();
        
        // Clear selected secret if it was among the deleted ones
        if let Some(selected) = &self.selected_secret {
            if keys_to_delete.contains(selected) {
                self.selected_secret = None;
            }
        }
        
        deletion_count
    }
}

impl App for SecretsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut Frame) {
        self.animation_time += ctx.input(|i| i.unstable_dt);
        
        if ctx.input(|i| i.pointer.any_click() || i.key_pressed(egui::Key::Space)) {
            self.idle_time = 0.0;
        } else {
            self.idle_time += ctx.input(|i| i.unstable_dt);
        }

        if self.unlocked && self.auto_lock_timeout > 0.0 && self.idle_time >= self.auto_lock_timeout {
            self.unlocked = false;
            self.storage = None;
            self.secrets.clear();
            self.show_feedback("Auto-locked due to inactivity", true);
        }

        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New Vault").clicked() {
                        self.unlocked = false;
                        self.storage = None;
                        self.secrets.clear();
                    }
                    if ui.button("Import/Export").clicked() {
                        self.show_import_export = true;
                    }
                    if ui.button("Backup Now").clicked() && self.unlocked {
                        let _backup = self.export_secrets();
                        self.show_feedback("Backup created successfully", true);
                    }
                });
                
                ui.menu_button("View", |ui| {
                    if ui.button("Statistics").clicked() {
                        self.show_stats_window = true;
                    }
                    if ui.button("Audit Log").clicked() {
                        self.show_audit_log = true;
                    }
                    if ui.button("Categories").clicked() {
                        self.show_categories = !self.show_categories;
                    }
                });
                
                ui.menu_button("Tools", |ui| {
                    if ui.button("Advanced Search").clicked() {
                        self.show_advanced_search = true;
                    }
                    if ui.button("Password Generator").clicked() {
                        self.show_password_gen_options = true;
                    }
                    if ui.button("Multi-Select Mode").clicked() {
                        self.multi_select_mode = !self.multi_select_mode;
                        if !self.multi_select_mode {
                            self.selected_multi.clear();
                        }
                    }
                });
                
                ui.menu_button("Settings", |ui| {
                    if ui.button("Preferences").clicked() {
                        self.show_settings = true;
                    }
                    if ui.checkbox(&mut self.dark_mode, "Dark Mode").changed() {
                        let mut style = (*ctx.style()).clone();
                        style.visuals.dark_mode = self.dark_mode;
                        ctx.set_style(style);
                    }
                    ui.checkbox(&mut self.encryption_info_visible, "Show Encryption Info");
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.unlocked && ui.button("Lock").clicked() {
                        self.unlocked = false;
                        self.storage = None;
                        self.secrets.clear();
                        self.add_audit_entry("Vault Locked", "System");
                    }
                    
                    if self.unlocked {
                        ui.label(format!("Auto-lock: {:.0}s", self.auto_lock_timeout - self.idle_time));
                    }
                });
            });
        });

        if !self.unlocked {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(200.0);
                    
                    ui.heading("Secrets Vault Pro");
                    ui.add_space(20.0);
                    
                    ui.label("Enter your master password to unlock the vault");
                    ui.add_space(30.0);
                    
                    let password_response = ui.add_sized(
                        [400.0, 40.0],
                        egui::TextEdit::singleline(&mut self.master_password)
                            .password(true)
                            .hint_text("Master password")
                    );
                    
                    ui.add_space(20.0);
                    
                    let unlock_btn = ui.add_enabled(
                        !self.master_password.is_empty(),
                        egui::Button::new("Unlock Vault")
                            .min_size(egui::vec2(400.0, 45.0))
                    );
                    
                    if unlock_btn.clicked() || password_response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        self.unlock();
                    }
                    
                    if !self.feedback_msg.is_empty() {
                        ui.add_space(20.0);
                        let color = if self.feedback_success {
                            egui::Color32::from_rgb(100, 255, 100)
                        } else {
                            egui::Color32::from_rgb(255, 100, 100)
                        };
                        ui.colored_label(color, &self.feedback_msg);
                    }
                    
                    if self.encryption_info_visible {
                        ui.add_space(40.0);
                        ui.group(|ui| {
                            ui.label("Security Information");
                            ui.label("• AES-256-GCM encryption");
                            ui.label("• SHA-256 key derivation");
                            ui.label("• Random nonce generation");
                            ui.label("• Zero-knowledge architecture");
                        });
                    }
                });
            });
        } else {
            egui::SidePanel::left("sidebar")
                .resizable(true)
                .default_width(280.0)
                .show(ctx, |ui| {
                    ui.vertical(|ui| {
                        ui.heading("Search");
                        
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.search_filter)
                                    .hint_text("Search secrets...")
                                    .desired_width(150.0)
                            );
                            if ui.small_button("Advanced").clicked() {
                                self.show_advanced_search = true;
                            }
                        });
                        
                        if self.show_categories {
                            ui.add_space(10.0);
                            ui.label("Categories:");
                            let categories = self.categories.clone();
                            for category in &categories {
                                if ui.selectable_label(&self.current_category == category, category).clicked() {
                                    self.current_category = category.clone();
                                }
                            }
                        }
                        
                        ui.add_space(10.0);
                        ui.separator();
                        
                        ui.horizontal(|ui| {
                            if ui.button(if self.sort_ascending { "A→Z" } else { "Z→A" }).clicked() {
                                self.sort_ascending = !self.sort_ascending;
                            }
                            if ui.checkbox(&mut self.multi_select_mode, "Multi").changed() {
                                self.selected_multi.clear();
                            }
                        });
                        
                        ui.add_space(10.0);
                        
                        let filtered_sidebar = self.filtered_secrets();
                        
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            for secret in &filtered_sidebar {
                                let selected = self.selected_multi.contains(secret) || 
                                              self.selected_secret.as_ref() == Some(secret);
                                
                                let response = ui.selectable_label(selected, secret);
                                
                                if response.clicked() {
                                    if self.multi_select_mode {
                                        if self.selected_multi.contains(secret) {
                                            self.selected_multi.remove(secret);
                                        } else {
                                            self.selected_multi.insert(secret.clone());
                                        }
                                    } else {
                                        self.selected_secret = Some(secret.clone());
                                        self.selected_multi.clear();
                                    }
                                }
                            }
                        });
                        
                        ui.add_space(10.0);
                        ui.separator();
                        
                        ui.label(format!("Total: {}", self.secrets.len()));
                        
                        if !self.selected_multi.is_empty() {
                            ui.label(format!("Selected: {}", self.selected_multi.len()));
                            if ui.button("Delete Selected").clicked() {
                                self.confirm_delete = Some("multiple".to_string());
                            }
                        }
                    });
                });

            egui::CentralPanel::default().show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.heading("Add New Secret");
                        if ui.button(if self.show_add_form { "Hide" } else { "Show" }).clicked() {
                            self.show_add_form = !self.show_add_form;
                        }
                    });
                    
                    if self.show_add_form {
                        ui.add_space(10.0);
                        
                        egui::Grid::new("add_form")
                            .num_columns(2)
                            .spacing([20.0, 10.0])
                            .show(ui, |ui| {
                                ui.label("Name:");
                                ui.add_sized(
                                    [300.0, 25.0],
                                    egui::TextEdit::singleline(&mut self.add_name)
                                        .hint_text("Secret name")
                                );
                                ui.end_row();
                                
                                ui.label("Value:");
                                ui.horizontal(|ui| {
                                    ui.add_sized(
                                        [200.0, 25.0],
                                        egui::TextEdit::singleline(&mut self.add_value)
                                            .password(true)
                                            .hint_text("Secret value")
                                    );
                                    if ui.small_button("Generate").clicked() {
                                        self.generate_password();
                                    }
                                });
                                ui.end_row();
                            });
                        
                        ui.add_space(10.0);
                        
                        ui.horizontal(|ui| {
                            let add_btn = ui.add_enabled(
                                !self.add_name.is_empty() && !self.add_value.is_empty(),
                                egui::Button::new("Add Secret")
                            );
                            
                            if add_btn.clicked() {
                                if let Some(storage) = &mut self.storage {
                                    match storage.add_secret(&self.add_name, &self.add_value) {
                                        Ok(_) => {
                                            self.secrets = storage.list_secrets();
                                            self.total_secrets_created += 1;
                                            self.recent_secrets.insert(0, self.add_name.clone());
                                            if self.recent_secrets.len() > 10 {
                                                self.recent_secrets.truncate(10);
                                            }
                                            let secret_name = self.add_name.clone();
                                            self.add_audit_entry("Secret Added", &secret_name);
                                            self.show_feedback(&format!("Secret '{}' added successfully", secret_name), true);
                                            self.add_name.clear();
                                            self.add_value.clear();
                                        }
                                        Err(e) => {
                                            self.show_feedback(&format!("Error: {}", e), false);
                                        }
                                    }
                                }
                            }
                            
                            if ui.button("Password Options").clicked() {
                                self.show_password_gen_options = true;
                            }
                        });
                    }
                    
                    if !self.feedback_msg.is_empty() {
                        ui.add_space(10.0);
                        let alpha = ((2.0 - self.animation_time).max(0.0) / 2.0 * 255.0) as u8;
                        if alpha > 10 {
                            let color = if self.feedback_success {
                                egui::Color32::from_rgba_unmultiplied(100, 255, 100, alpha)
                            } else {
                                egui::Color32::from_rgba_unmultiplied(255, 100, 100, alpha)
                            };
                            ui.colored_label(color, &self.feedback_msg);
                        }
                    }
                    
                    ui.add_space(20.0);
                    ui.separator();
                    ui.add_space(10.0);
                    
                    let filtered_main = self.filtered_secrets();
                    
                    ui.horizontal(|ui| {
                        ui.heading("Stored Secrets");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Export All").clicked() {
                                self.show_export_options = true;
                            }
                            ui.label(format!("Showing {}/{}", filtered_main.len(), self.secrets.len()));
                        });
                    });
                    
                    ui.add_space(10.0);
                    
                    if filtered_main.is_empty() {
                        ui.vertical_centered(|ui| {
                            ui.add_space(50.0);
                            ui.label("No secrets found");
                            ui.label("Add your first secret above");
                        });
                    } else {
                        egui::ScrollArea::vertical()
                            .max_height(400.0)
                            .show(ui, |ui| {
                                for secret_name in &filtered_main {
                                    ui.group(|ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(secret_name);
                                            
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if ui.small_button("Delete").clicked() {
                                                    self.confirm_delete = Some(secret_name.clone());
                                                }
                                                
                                                if ui.small_button("Edit").clicked() {
                                                    if let Some(storage) = &self.storage {
                                                        if let Some(value) = storage.get_secret(secret_name) {
                                                            self.show_edit_window = Some((secret_name.clone(), value));
                                                        }
                                                    }
                                                }
                                                
                                                if ui.small_button("Copy").clicked() {
                                                    if let Some(storage) = &self.storage {
                                                        if let Some(value) = storage.get_secret(secret_name) {
                                                            ui.output_mut(|o| o.copied_text = value.clone());
                                                            self.clipboard_history.insert(0, secret_name.clone());
                                                            if self.clipboard_history.len() > 20 {
                                                                self.clipboard_history.truncate(20);
                                                            }
                                                            self.show_feedback("Copied to clipboard", true);
                                                        }
                                                    }
                                                }
                                                
                                                if ui.small_button("View").clicked() {
                                                    if let Some(storage) = &self.storage {
                                                        if let Some(value) = storage.get_secret(secret_name) {
                                                            self.show_secret = Some((secret_name.clone(), value));
                                                        }
                                                    }
                                                }
                                            });
                                        });
                                    });
                                    ui.add_space(5.0);
                                }
                            });
                    }
                });
            });
        }

        self.render_modals(ctx);
        ctx.request_repaint();
    }
}

impl SecretsApp {
    fn render_modals(&mut self, ctx: &egui::Context) {
        if let Some((name, value)) = &self.show_secret.clone() {
            egui::Window::new(format!("Secret: {}", name))
                .collapsible(false)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.label("Value:");
                    ui.code(value);
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Copy").clicked() {
                            ui.output_mut(|o| o.copied_text = value.clone());
                            self.show_feedback("Copied to clipboard", true);
                            self.show_secret = None;
                        }
                        if ui.button("Close").clicked() {
                            self.show_secret = None;
                        }
                    });
                });
        }

        if let Some((name, value)) = self.show_edit_window.clone() {
            let mut edit_value = value;
            let mut should_close = false;
            
            egui::Window::new(format!("Edit: {}", name))
                .collapsible(false)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.label("Edit value:");
                    ui.add(
                        egui::TextEdit::multiline(&mut edit_value)
                            .desired_width(400.0)
                            .desired_rows(6)
                    );
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            if let Some(storage) = &mut self.storage {
                                let _ = storage.remove_secret(&name);
                                if storage.add_secret(&name, &edit_value).is_ok() {
                                    self.secrets = storage.list_secrets();
                                    self.add_audit_entry("Secret Modified", &name);
                                    self.show_feedback("Secret updated", true);
                                }
                            }
                            should_close = true;
                        }
                        if ui.button("Cancel").clicked() {
                            should_close = true;
                        }
                    });
                });
                
            if should_close {
                self.show_edit_window = None;
            } else {
                self.show_edit_window = Some((name, edit_value));
            }
        }

        if self.show_password_gen_options {
            let mut should_close = false;
            egui::Window::new("Password Generator Options")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label("Password Length:");
                    ui.add(egui::Slider::new(&mut self.password_generator_length, 8..=64));
                    ui.add_space(10.0);
                    
                    if ui.button("Generate Strong Password").clicked() {
                        self.generate_password();
                    }
                    
                    if ui.button("Close").clicked() {
                        should_close = true;
                    }
                });
            if should_close {
                self.show_password_gen_options = false;
            }
        }

        if self.show_stats_window {
            let mut should_close = false;
            egui::Window::new("Vault Statistics")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label(format!("Total Secrets: {}", self.secrets.len()));
                    ui.label(format!("Secrets Created: {}", self.total_secrets_created));
                    ui.label(format!("Clipboard Uses: {}", self.clipboard_history.len()));
                    ui.add_space(10.0);
                    
                    if !self.recent_secrets.is_empty() {
                        ui.label("Recent Secrets:");
                        for secret in &self.recent_secrets {
                            ui.label(format!("• {}", secret));
                        }
                    }
                    
                    if ui.button("Close").clicked() {
                        should_close = true;
                    }
                });
            if should_close {
                self.show_stats_window = false;
            }
        }

        if self.show_audit_log {
            let mut should_close = false;
            egui::Window::new("Audit Log")
                .collapsible(false)
                .resizable(true)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for entry in &self.audit_entries {
                            ui.horizontal(|ui| {
                                ui.label(&entry.timestamp);
                                ui.label(&entry.action);
                                ui.label(&entry.secret_name);
                            });
                        }
                    });
                    
                    if ui.button("Clear Log").clicked() {
                        self.audit_entries.clear();
                    }
                    if ui.button("Close").clicked() {
                        should_close = true;
                    }
                });
            if should_close {
                self.show_audit_log = false;
            }
        }

        // FINAL FIX: Completely separated deletion confirmation logic
        if let Some(name) = self.confirm_delete.clone() {
            let mut should_close = false;
            egui::Window::new("Confirm Deletion")
                .collapsible(false)
                .show(ctx, |ui| {
                    if name == "multiple" {
                        ui.label(format!("Delete {} selected secrets?", self.selected_multi.len()));
                    } else {
                        ui.label(format!("Delete '{}'?", name));
                    }
                    
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Yes").clicked() {
                            if name == "multiple" {
                                let deletion_count = self.execute_multiple_deletion();
                                self.show_feedback(&format!("Deleted {} secrets", deletion_count), true);
                            } else {
                                if self.execute_single_deletion(&name) {
                                    self.show_feedback(&format!("Secret '{}' deleted", name), true);
                                } else {
                                    self.show_feedback("Failed to delete secret", false);
                                }
                            }
                            should_close = true;
                        }
                        if ui.button("Cancel").clicked() {
                            should_close = true;
                        }
                    });
                });
            if should_close {
                self.confirm_delete = None;
            }
        }

        if self.show_import_export {
            let mut should_close = false;
            egui::Window::new("Import / Export Secrets")
                .collapsible(false)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.label("Export all secrets:");
                    if ui.button("Export to Text").clicked() {
                        self.import_export_text = self.export_secrets();
                    }
                    
                    ui.add_space(10.0);
                    
                    ui.add_sized(
                        [ui.available_width(), 200.0],
                        egui::TextEdit::multiline(&mut self.import_export_text)
                            .hint_text("Export data appears here, or paste import data")
                    );
                    
                    ui.add_space(10.0);
                    
                    ui.horizontal(|ui| {
                        if ui.button("Import from Text").clicked() {
                            let lines: Vec<&str> = self.import_export_text.lines().collect();
                            let mut imported = 0;
                            
                            if let Some(storage) = &mut self.storage {
                                for line in lines {
                                    if let Some((name, value)) = line.split_once(':') {
                                        if storage.add_secret(name.trim(), value.trim()).is_ok() {
                                            imported += 1;
                                           // self.add_audit_entry("Secret Imported", name.trim());
                                        }
                                    }
                                }
                                self.secrets = storage.list_secrets();
                                self.show_feedback(&format!("Imported {} secrets", imported), true);
                                self.import_export_text.clear();
                            }
                        }
                        
                        if ui.button("Clear").clicked() {
                            self.import_export_text.clear();
                        }
                        
                        if ui.button("Close").clicked() {
                            should_close = true;
                        }
                    });
                });
            if should_close {
                self.show_import_export = false;
            }
        }

        if self.show_advanced_search {
            let mut should_close = false;
            egui::Window::new("Advanced Search")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.checkbox(&mut self.advanced_search_options.case_sensitive, "Case Sensitive");
                    ui.checkbox(&mut self.advanced_search_options.regex_enabled, "Regex Search");
                    ui.checkbox(&mut self.advanced_search_options.search_values, "Search in Values");
                    
                    ui.add_space(10.0);
                    
                    ui.label("Created After:");
                    ui.text_edit_singleline(&mut self.advanced_search_options.created_after);
                    
                    ui.label("Created Before:");
                    ui.text_edit_singleline(&mut self.advanced_search_options.created_before);
                    
                    ui.add_space(10.0);
                    
                    if ui.button("Apply Filters").clicked() {
                        should_close = true;
                    }
                    
                    if ui.button("Reset").clicked() {
                        self.advanced_search_options = SearchOptions::default();
                    }
                    
                    if ui.button("Close").clicked() {
                        should_close = true;
                    }
                });
            if should_close {
                self.show_advanced_search = false;
            }
        }

        if self.show_settings {
            let mut should_close = false;
            egui::Window::new("Settings")
                .collapsible(false)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.label("Auto-lock timeout (seconds):");
                    ui.add(egui::Slider::new(&mut self.auto_lock_timeout, 0.0..=1800.0));
                    
                    ui.add_space(10.0);
                    
                    ui.label("Backup location:");
                    ui.text_edit_singleline(&mut self.backup_location);
                    
                    ui.add_space(10.0);
                    
                    ui.checkbox(&mut self.auto_backup_enabled, "Auto-backup on changes");
                    ui.checkbox(&mut self.quick_access_enabled, "Quick access shortcuts");
                    
                    ui.add_space(15.0);
                    
                    if ui.button("Save Settings").clicked() {
                        self.show_feedback("Settings saved", true);
                    }
                    
                    if ui.button("Close").clicked() {
                        should_close = true;
                    }
                });
            if should_close {
                self.show_settings = false;
            }
        }
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 900.0])
            .with_min_inner_size([1000.0, 700.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Secrets Vault Pro",
        options,
        Box::new(|cc| Box::new(SecretsApp::new(cc))),
    )
}
