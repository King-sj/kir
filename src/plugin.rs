use crate::ast::Program;

pub trait Plugin {
    fn name(&self) -> &str;
    fn run(&mut self, program: &mut Program) -> Result<(), String>;
}

pub struct PluginManager {
    plugins: Vec<Box<dyn Plugin>>,
}

impl PluginManager {
    pub fn new() -> Self {
        PluginManager { plugins: Vec::new() }
    }

    pub fn add_plugin(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.push(plugin);
    }

    pub fn run_all(&mut self, program: &mut Program) -> Result<(), String> {
        for plugin in &mut self.plugins {
            println!("Running plugin: {}", plugin.name());
            plugin.run(program)?;
        }
        Ok(())
    }
}

// Example Optimization Plugin
pub struct DeadCodeElimination;
impl Plugin for DeadCodeElimination {
    fn name(&self) -> &str { "DeadCodeElimination" }
    fn run(&mut self, _program: &mut Program) -> Result<(), String> {
        // Placeholder implementation
        Ok(())
    }
}

// Example Safety Check Plugin
pub struct SafetyChecker;
impl Plugin for SafetyChecker {
    fn name(&self) -> &str { "SafetyChecker" }
    fn run(&mut self, _program: &mut Program) -> Result<(), String> {
        // Placeholder implementation
        Ok(())
    }
}
