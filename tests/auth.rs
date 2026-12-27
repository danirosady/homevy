use laravel::testing::prelude::*;

use app::models::User;

#[laravel::test]
async fn the_register_page_renders(app: Application) {
    app.get("/register").await.assert_ok().assert_see("Konfirmasi Password");
}

#[laravel::test]
async fn registration_requires_password_confirmation(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "Taylor"),
            ("email", "taylor@laravel.com"),
            ("password", "secret123"),
        ])
        .await
        .assert_invalid(&["password"]);

    let users: Option<User> = User::query()
        .filter(User::email.eq("taylor@laravel.com"))
        .first()
        .await?;

    assert!(users.is_none());

    Ok(())
}

#[laravel::test]
async fn users_can_register(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "Taylor"),
            ("email", "taylor@laravel.com"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
        ])
        .await
        .assert_redirect_to("/dashboard");

    let user: Option<User> = User::query()
        .filter(User::email.eq("taylor@laravel.com"))
        .first()
        .await?;

    assert!(user.is_some());

    Ok(())
}
