use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_login_and_login_renders(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");
}
