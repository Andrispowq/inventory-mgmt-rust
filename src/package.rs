use uuid::Uuid;

#[derive(Debug, Clone, Ord, Eq, PartialEq, PartialOrd)]
pub struct Package {
    pub id: Uuid,
    pub name: String,
    pub manufacturer: String,
    pub weight: u32
}

impl Package {
    pub fn new_explicit(id: Uuid, name: &str, manufacturer: &str, weight: u32) -> Package {
        Package {
            id,
            name: String::from(name),
            manufacturer: String::from(manufacturer),
            weight
        }
    }

    pub fn new_explicit_s(id: Uuid, name: String, manufacturer: String, weight: u32) -> Package {
        Package {
            id,
            name,
            manufacturer,
            weight
        }
    }

    pub fn new(name: &str, manufacturer: &str, weight: u32) -> Package {
        Self::new_explicit(Uuid::new_v4(), name, manufacturer, weight)
    }

    pub fn new_s(name: String, manufacturer: String, weight: u32) -> Package {
        Self::new_explicit_s(Uuid::new_v4(), name, manufacturer, weight)
    }
}