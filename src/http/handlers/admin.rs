use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{AdminPolicy, User};

/// The platform's administration, for administrators only. It grows into user and invitation management later.
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AdminPolicy::access, ()).await?;

    Ok(inertia::render("Admin/Home", props! { name => &user.name }))
}
