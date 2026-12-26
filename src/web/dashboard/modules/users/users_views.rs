use maud::{Markup, html};

use crate::app::auth::User;

pub fn users(users: &[User], search: &str, limit: u32, next_offset: u32) -> Markup {
    html! {
        .container data-scope="users" {
            article {
                .body {
                    fieldset {
                        input type="search"
                            placeholder="Buscar..."
                            name="search"
                            hx-get=(format!("/dashboard/users?fragment=list&limit={limit}"))
                            hx-trigger="input changed delay:500ms"
                            hx-target="#rows" {}
                    }

                    table {
                        thead {
                            tr {
                                th { "Nombre" }
                                th { "Email" }
                            }
                        }
                        tbody #rows {
                            (users_list(users, search, limit, next_offset))
                        }
                    }
                }
            }
        }
    }
}

pub fn users_list(users: &[User], search: &str, limit: u32, next_offset: u32) -> Markup {
    html! {
        @for (index, user) in users.iter().enumerate() {
            @let is_last = index == users.len() - 1;
            tr
                hx-trigger=[is_last.then_some("revealed")]
                hx-get=[is_last.then_some(format!("/dashboard/users?fragment=list&search={search}&limit={limit}&offset={next_offset}"))]
                hx-swap=[is_last.then_some("after")] {
                td { (user.name) }
                td { (user.email) }
            }
        }
    }
}
