use actix_web::web::{Data, Path, Query, ReqData};
use actix_web::{HttpRequest, get, post};
use maud::Markup;
use serde::Deserialize;

use super::orders_views as views;
use crate::app::App;
use crate::app::auth::{Organization, Role};
use crate::infra::Id;
use crate::web::dashboard::modules::base::{Content, page};
use crate::web::errors::WebResult;

#[derive(Deserialize)]
pub struct OrdersQuery {
    fragment: Option<String>,
    search: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
}

#[get("/orders")]
pub async fn order_list(
    app: Data<App>,
    org: ReqData<Organization>,
    role: ReqData<Role>,
    query: Query<OrdersQuery>,
    req: HttpRequest,
) -> WebResult<Markup> {
    match query.fragment.as_deref() {
        Some("create") => Ok(views::create_order(&10)),
        Some("search") => Ok(views::user_search(&10)),
        Some("create_user") => Ok(views::create_user()),
        Some("users") => {
            let users = app
                .auth
                .users
                .find_by_organization_id(&org.id, &query.search, &query.limit, &query.offset)
                .await?;
            Ok(views::user_list(&users))
        }
        _ => {
            let orders = app.store.orders.get_by_organization_id(&org.id).await?;

            Ok(page(&Content {
                title: "Ordenes de Pago",
                path: req.path(),
                org: &org,
                role: &role,
                content: views::order_list(&orders),
            }))
        }
    }
}

#[get("/orders/{order_id}")]
pub async fn order_details(
    app: Data<App>,
    org: ReqData<Organization>,
    role: ReqData<Role>,
    req: HttpRequest,
    order_id: Path<Id>,
) -> WebResult<Markup> {
    let order = app
        .store
        .orders
        .get_by_organization_id_and_id(&org.id, &order_id)
        .await?;
    Ok(page(&Content {
        title: "Detalles de Orden de Pago",
        path: req.path(),
        org: &org,
        role: &role,
        content: views::order_details(order),
    }))
}

#[post("/orders/{order_id}/approve")]
pub async fn approve_order(
    app: Data<App>,
    org: ReqData<Organization>,
    order_id: Path<Id>,
) -> WebResult<Markup> {
    app.store.orders.approve(&org.id, &order_id).await?;
    let order = app
        .store
        .orders
        .get_by_organization_id_and_id(&org.id, &order_id)
        .await?;
    Ok(views::order_info(&order))
}

#[post("/orders/{order_id}/cancel")]
pub async fn cancel_order(
    app: Data<App>,
    org: ReqData<Organization>,
    order_id: Path<Id>,
) -> WebResult<Markup> {
    app.store.orders.cancel(&org.id, &order_id).await?;
    let order = app
        .store
        .orders
        .get_by_organization_id_and_id(&org.id, &order_id)
        .await?;
    Ok(views::order_info(&order))
}
