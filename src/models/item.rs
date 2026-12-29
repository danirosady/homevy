use laravel::model::{create, model};
use serde::Deserialize;

#[model(table = "items")] // untuk menghubungkan model dengan table items
#[derive(Deserialize)] // untuk memparsing ke part objects

pub struct Item {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub category: String,
    pub quantity: i32,
    pub location: String,
    pub notes: Option<String>,
    // pub created_at: chrono::DateTime<chrono::Utc>,
    // pub updated_at: chrono::DateTime<chrono::Utc>,
}

pub struct ItemFactory {
    pub user_id: u64,
    pub name: String,
    pub category: String,
    pub quantity: i32,
    pub location: String,
    pub notes: Option<String>,
}

impl ItemFactory {
    pub fn for_user(user_id: u64) -> Self {
        Self {
            user_id,
            name: "Barang Contoh".to_string(),
            category: "Umum".to_string(),
            quantity: 1,
            location: "Rumah".to_string(),
            notes: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn category(mut self, category: impl Into<String>) -> Self {
        self.category = category.into();
        self
    }

    pub fn quantity(mut self, quantity: i32) -> Self {
        self.quantity = quantity;
        self
    }

    pub fn location(mut self, location: impl Into<String>) -> Self {
        self.location = location.into();
        self
    }

    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }

    pub async fn create(self) -> laravel::Result<Item> {
        create!(Item {
            user_id: self.user_id,
            name: self.name,
            category: self.category,
            quantity: self.quantity,
            location: self.location,
            notes: self.notes,
        })
        .await
    }
}
