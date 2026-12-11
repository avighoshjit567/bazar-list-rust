use laravel::event::Event;

#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}

/// Tells every open copy of a list's page that its items or members changed.
#[derive(Event)]
#[event(broadcast(private = "lists.{list_id}"))]
pub struct ListChanged {
    pub list_id: u64,
}
