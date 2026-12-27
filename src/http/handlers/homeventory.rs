use laravel::prelude::*;
use laravel::view::View;

pub async fn index() -> View {
    view("homeventory.index", data! {})
}
