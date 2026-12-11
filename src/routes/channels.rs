use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::{List, User};

pub fn routes(channel: &mut Channels) {
    channel.private("lists.{list}", list);
}

async fn list(list: List, user: Authenticated<User>) -> laravel::Result<bool> {
    list.has_member(&user).await
}
