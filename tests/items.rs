use app::models::{Item, ItemFactory, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn create_test_user(email: &str) -> laravel::Result<User> {
    create!(User {
        name: "Test User",
        email,
        password: "password123",
    })
    .await
}

async fn create_test_item(user: &User) -> laravel::Result<Item> {
    create!(Item {
        user_id: user.id,
        name: "Test Item",
        category: "Umum",
        quantity: 1,
        location: "Rumah",
    })
    .await
}

#[laravel::test]
async fn guest_cannot_access_items_index(app: Application) {
    app.get("/items").await.assert_unauthorized();
}

#[laravel::test]
async fn user_can_create_item(app: Application) -> laravel::Result<()> {
    let user = create_test_user("test@example.com").await?;
    app.post("/items").acting_as(&user)
    .form([
        ("name", "Test Item"),
        ("category", "Umum"),
        ("quantity", "1"),
        ("location", "Rumah"),
    ])
    .await
    .assert_redirect_to("/items");

    let items = Item::query()
    .filter(Item::user_id.eq(user.id))
    .get()
    .await?;

    assert_eq!(items.len(), 1);
    assert_eq!(items[0].name, "Test Item");
    assert_eq!(items[0].category, "Umum");
    assert_eq!(items[0].quantity, 1);
    assert_eq!(items[0].location, "Rumah");
    Ok(())
}

#[laravel::test]
async fn store_validation_required_fields(app: Application) -> laravel::Result<()> {
    let user = create_test_user("test@example.com").await?;
    app.post("/items").acting_as(&user)
    .from("/items/create")
    .form([
        ("name", ""),
        ("category", ""),
        ("quantity", ""),
        ("location", ""),
    ])
    .await
    .assert_redirect_back_with_errors(&["name", "category", "quantity", "location"]);
    Ok(())
}

#[laravel::test]
async fn user_dan_update_own_item(app: Application) -> laravel::Result<()> {
    let user = create_test_user("test@example.com").await?;
    let item = ItemFactory::for_user(user.id)
    .name("Test Item")
    .create()
    .await?;

    app.post(format!("/items/{}", item.id))
    .acting_as(&user)
    .form([
        ("name", "Test Item"),
        ("category", "Invalid Category"),
        ("quantity", "1"),
        ("location", "Rumah"),
    ])
    .await
    .assert_redirect_to("/items");

    let updated = Item::find_or_fail(item.id).await?;
    assert_eq!(updated.name, "Test Item");
    assert_eq!(updated.category, "Invalid Category");
    assert_eq!(updated.quantity, 1);
    assert_eq!(updated.location, "Rumah");
    Ok(())
}

#[laravel::test]
async fn user_can_delete_own_item(app: Application) -> laravel::Result<()> {
        let user = create_test_user("test@example.com").await?;
        let item = ItemFactory::for_user(user.id)
        .create()
        .await?;
        app.post(format!("/items/{}/delete", item.id))
        .acting_as(&user)
        .form(json!({}))
        .await
        .assert_redirect_to("/items");

        let remaining = Item::query()
        .filter(Item::user_id.eq(user.id))
        .get()
        .await?;

        assert_eq!(remaining.len(), 0);

        Ok(())
}

