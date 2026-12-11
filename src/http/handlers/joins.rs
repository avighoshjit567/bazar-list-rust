use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::lists;
use crate::models::{List, Membership, User};

// A GET, so tapping the share link is all it takes to join...
pub async fn store(Authenticated(user): Authenticated<User>, list: List) -> laravel::Result<Redirect> {
    let message = match list.add_member(&user).await? {
        Membership::Joined => format!("You joined {}.", list.name),
        Membership::AlreadyMember => format!("You are already on {}.", list.name),
    };

    inertia::flash("toast", message)?;

    Ok(redirect!(lists::show, &list))
}
