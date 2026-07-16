use crate::models::Summary;

pub struct Report {
    components: Vec<Box<dyn Summary>>
}

impl Report {
    pub fn new() -> Self {
        Report { components: Vec::new() }
    }

    pub fn add_components(&mut self, component: Box<dyn Summary>) {
        self.components.push(component);
    }

    pub fn generate(&self) {
        println!("Report generate");
        self.components.iter().for_each(|component| {
            println!("{}",component.summarize());
        })
    }
}
