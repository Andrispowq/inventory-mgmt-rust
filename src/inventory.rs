use std::cmp::Ordering;
use std::collections::HashMap;
use uuid::Uuid;

pub trait Inventory<T: Clone> {
    fn set(&self) -> Vec<T>;
    fn get_by_id(&self, id: Uuid) -> &T;
    
    fn query<FilterFn, ProjectFn, NewType: Ord>(&self, 
                where_q: FilterFn,
                project: ProjectFn,
                ordering: Ordering) -> Vec<NewType>
    where
        FilterFn: Fn(&T) -> bool,
        ProjectFn: Fn(&T) -> NewType;
    
    
    fn filter<F>(&self, predicate: F) -> Vec<T>
    where
        F: Fn(&T) -> bool;
    
    fn any<F>(&self, predicate: F) -> bool
    where
        F: Fn(&T) -> bool;
    fn all<F>(&self, predicate: F) -> bool
    where
        F: Fn(&T) -> bool;

    fn add(&mut self, item: T);
    fn remove(&mut self, id: Uuid);
}

pub struct ItemInventory<T: Clone> {
    objects: HashMap<Uuid, T>
}

impl<T: Clone> ItemInventory<T> {
    pub fn new() -> ItemInventory<T> {
        ItemInventory {
            objects: HashMap::new()
        }
    }
}

impl<T: Clone> Inventory<T> for ItemInventory<T> {
    fn set(&self) -> Vec<T> {
        self.objects.values().cloned().collect()
    }

    fn get_by_id(&self, id: Uuid) -> &T {
        &self.objects[&id]
    }

    fn filter<F>(&self, predicate: F) -> Vec<T>
    where
        F: Fn(&T) -> bool,
    {
        self.objects
            .values()
            .filter(|value| predicate(value))
            .cloned()
            .collect()
    }

    fn add(&mut self, item: T) {
        self.objects.insert(Uuid::new_v4(), item);
    }

    fn remove(&mut self, id: Uuid) {
        self.objects.remove(&id);
    }

    fn query<FilterFn, ProjectFn, NewType: Ord>(&self, 
                                           where_q: FilterFn, 
                                           project: ProjectFn, 
                                           ordering: Ordering) -> Vec<NewType>
    where
        FilterFn: Fn(&T) -> bool,
        ProjectFn: Fn(&T) -> NewType
    {
        let filtered = self.filter(where_q);
        let mut projected: Vec<NewType> = filtered.iter().map(project).collect();
        projected.sort();
        projected
    }

    fn any<F>(&self, predicate: F) -> bool
    where
        F: Fn(&T) -> bool
    {
        self.objects.values().any(predicate)
    }

    fn all<F>(&self, predicate: F) -> bool
    where
        F: Fn(&T) -> bool
    {
        self.objects.values().all(predicate)
    }
}
