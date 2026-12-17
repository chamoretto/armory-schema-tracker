pub mod app;
pub mod model;
pub mod ui;

#[cfg(test)]
#[global_allocator]
static ALLOC: model::alloc_counter::Counting = model::alloc_counter::Counting;
