use crate::models::{Item, User};
use laravel::auth::Authenticated;
use laravel::db::col;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Valid, Validate};
use laravel::view::View;
use serde::Deserialize;

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct ItemForm {
    #[validate(required, min_length(3))]
    pub name: String,

    #[validate(required)]
    pub category: String,

    #[validate(required, min_value(1))]
    pub quantity: i32,

    #[validate(required, min_length(5))]
    pub location: String,

    pub notes: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    let items: Vec<Item> = Item::query()
        .filter(col("user_id").eq(user.id))
        .order_by(col("id").desc())
        .get()
        .await?;
    let total_items = items.len();
    Ok(view(
        "items.index",
        data! {
            user_name => user.name,
            items,
            total_items,
        },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> View {
    view("items.create", data! { user_name => user.name })
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ItemForm>,
) -> laravel::Result<Redirect> {
    create!(Item {
        user_id: user.id,
        name: input.name,
        category: input.category,
        quantity: input.quantity,
        location: input.location,
        notes: input.notes,
    })
    .await?;

    Ok(Redirect::to("/items"))
}

pub async fn edit(
    Authenticated(user): Authenticated<User>,
    Params(item_id): Params<u64>,
) -> laravel::Result<View> {
    let item = Item::find_or_fail(item_id).await?;
    laravel::abort_if(item.user_id != user.id, 403)?;

    Ok(view(
        "items.edit",
        data! { user_name => user.name, item => item },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(item_id): Params<u64>,
    Valid(input): Valid<ItemForm>,
) -> laravel::Result<Redirect> {
    let mut item = Item::find_or_fail(item_id).await?;
    laravel::abort_if(item.user_id != user.id, 403)?;

    update!(item {
        name: input.name,
        category: input.category,
        quantity: input.quantity,
        location: input.location,
        notes: input.notes,
    })
    .await?;

    Ok(Redirect::to("/items"))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(item_id): Params<u64>,
) -> laravel::Result<Redirect> {
    let item = Item::find_or_fail(item_id).await?;
    laravel::abort_if(item.user_id != user.id, 403)?;

    item.delete().await?;

    Ok(Redirect::to("/items"))
}
