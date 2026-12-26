use actix_web::web::{Data, Query, ReqData};
use actix_web::{HttpRequest, get};
use maud::Markup;
use serde::Deserialize;

use crate::app::App;
use crate::app::auth::{Organization, Role};
use crate::web::dashboard::modules::base::{Content, page};
use crate::web::errors::WebResult;

use super::users_views as views;

#[derive(Deserialize)]
pub struct UsersQuery {
    pub fragment: Option<String>,
    pub search: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[get("/users")]
pub async fn get_users(
    app: Data<App>,
    org: ReqData<Organization>,
    role: ReqData<Role>,
    req: HttpRequest,
    query: Query<UsersQuery>,
) -> WebResult<Markup> {
    let users = app
        .auth
        .users
        .find_by_organization_id(&org.id, &query.search, &query.limit, &query.offset)
        .await?;

    let content = match query.fragment.as_deref() {
        Some("list") => {
            let limit = query.limit.unwrap_or_default();
            let offset = query.offset.unwrap_or_default();
            let next_offset = limit + offset;
            views::users_list(
                &users,
                &query.search.as_deref().unwrap_or_default(),
                limit,
                next_offset,
            )
        }

        _ => page(&Content {
            title: "Usuarios",
            path: req.path(),
            role: &role,
            org: &org,
            content: views::users(&users, "", 10, 10),
        }),
    };

    Ok(content)
}
