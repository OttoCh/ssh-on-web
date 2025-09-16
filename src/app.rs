use std::collections::HashMap;

use egui::{Color32, RichText};

#[derive(serde::Deserialize, serde::Serialize)]
struct SavedScenario {
    group: String,
    scenario: String,
    hostname: String,
    username: String,
    password: String,
    console_command: String,
}


#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct SshApp {
    hostname: String,
    username: String,
    password: String,
    console_command: String,
    console_response: String,

    group_input: String,
    saved_group: Vec<String>,
    chosen_saved_group: String,

    scenario_input: String,
    saved_scenario: HashMap<String, Vec<String>>,
    chosen_saved_scenario: (String, String),

    all_scenario: Vec<SavedScenario>
}

impl Default for SshApp {
    fn default() -> Self {
        Self { 
            hostname: String::from(""), 
            username: String::from(""), 
            password: String::from(""), 
            console_command: String::from(""), 
            console_response: String::from(""),

            group_input: String::new(),
            saved_group: Vec::new(),
            chosen_saved_group: String::from(""),
            
            scenario_input: String::new(),
            saved_scenario: HashMap::new(),
            chosen_saved_scenario: (String::from(""), String::from("")),

            all_scenario: Vec::new()
        }
    }
}

// The saving value
impl SshApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            Default::default()
        }
    }
}

impl eframe::App for SshApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("SSH Web Executor Tool");
            
            self.input_list_of_hostname(ui);
            
            ui.separator();

            ui.label("Console Command:");

            ui.vertical_centered_justified(|ui| {
                ui.text_edit_multiline(&mut self.console_command);
            });

            ui.separator();
            
            ui.label("Console Response: ");
            ui.vertical_centered_justified(|ui| {
                ui.text_edit_multiline(&mut self.console_response);
            });

            ui.set_max_width(ui.min_size().x);
        });
    }
}

impl SshApp {

    fn input_grid_contents(&mut self, ui: &mut egui::Ui) {
        ui.label("Group on: ");
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Center), |ui| {
            ui.text_edit_singleline(&mut self.group_input);
        });
        ui.end_row();

        ui.label("Scenario Name: ");
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Center), |ui| {
            ui.text_edit_singleline(&mut self.scenario_input);
        });
        ui.end_row();

        ui.label("Hostname: ");
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Center), |ui| {
            ui.text_edit_singleline(&mut self.hostname);
        });
        ui.end_row();

        ui.label("Username: ");
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Center), |ui| {
            ui.text_edit_singleline(&mut self.username);
        });
        ui.end_row();

        ui.label("Password: ");
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Center), |ui| {
            ui.add(egui::TextEdit::singleline(&mut self.password).password(true));
        });
        ui.end_row();

        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Center), |ui| {
            let save_input_button = ui.button(RichText::new("Save"));
            if save_input_button.clicked() {
                self.save_scenario();
            }

        });
        let _ = ui.button(RichText::new("Delete"));
        ui.end_row();



    }

    fn input_list_of_hostname(&mut self, ui: &mut egui::Ui) {
        let Self {
            saved_group,
            chosen_saved_group,
            saved_scenario,
            chosen_saved_scenario,
            ..
        } = self;

        egui::ComboBox::from_label("Choose Scenario Group")
            .selected_text(format!("{chosen_saved_group:?}"))
            .show_ui(ui, |ui| {
                for group in saved_group {
                    ui.selectable_value(chosen_saved_group, group.to_string(), group.to_string());
                }
            });

        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Center), |ui| {
            egui::ScrollArea::vertical()
                .max_height(100.0)
                .show(ui, |ui| {
                egui::Grid::new("host_list")
                    .num_columns(3)
                    .spacing([4.0, 4.0])
                    .min_col_width(200.0)
                    .striped(true)
                    .show(ui, |ui| {
                        let mut index: i8 = 0;
                        for (scenario_group, scenario_list) in saved_scenario.iter() {
                            if scenario_group == chosen_saved_group {
                                for scenario in scenario_list.iter() {
                                    Self::scenario_button(scenario, scenario_group, chosen_saved_scenario, ui);
                                    index = index + 1;
                                    if index >= 3 {
                                        ui.end_row();
                                        index = 0;
                                    }
                                }
                            }
                        }
                    });
            });
        });

        
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Load scenario ").color(Color32::GRAY));
        });

        egui::Grid::new("input_grid2")
            .num_columns(2)
            .spacing([40.0, 2.0])
            .min_col_width(200.0)
            .striped(true)
            .show(ui, |ui| {
                self.input_grid_contents(ui);
            });
    }

    fn scenario_button(scenario_name: &String, group_name: &String, chosen_saved_scenario: &mut (String, String), ui: &mut egui::Ui) {
        let scenario_choose_button = ui.button(scenario_name);
        if scenario_choose_button.clicked() {
            println!("Choose {} group: {}", scenario_name, group_name);
            *chosen_saved_scenario = (String::from(group_name.clone()), String::from(scenario_name.clone()))
        }
    }

    fn save_scenario(&mut self) {
        println!("Save this scenario {}", self.hostname);
        self.all_scenario.push(
            SavedScenario{
                group: self.group_input.clone(),
                scenario: self.scenario_input.clone(),
                hostname: self.hostname.clone(),
                username: self.username.clone(),
                password: self.password.clone(),
                console_command: self.console_command.clone(),
            }
        );
        if!self.saved_group.contains(&self.group_input) {
            // This is a new group, add it to Vec list of group
            self.saved_group.push(self.group_input.clone());
        }

        if !self.saved_scenario.contains_key(&self.group_input) {
            // This is a new group! add a new entry to hash map
            self.saved_scenario.insert(
                self.group_input.clone(),
                vec![self.scenario_input.clone()]
            );
        }
        else {
            // This is an existing group, just add the scenario, there should be one already there
            // Add new scenario to this vec
            if let Some(existing_scenario) = self.saved_scenario.get_mut(&self.group_input) {
                existing_scenario.push(
                    self.scenario_input.clone()
                );
            }
        }
    }

    fn load_scenario(scenario_name: &String) {
        //TODO: finish this
    }

    fn delete_scenario(scenario_name: &String) {
        //TODO: finish this
    }

}