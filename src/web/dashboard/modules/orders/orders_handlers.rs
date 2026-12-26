use actix_web::web::{Data, Form, Path, Query, ReqData};
use actix_web::{HttpRequest, HttpResponse, get, post};
use maud::Markup;
use serde::Deserialize;

use super::orders_views as views;
use crate::app::auth::{Organization, Role};
use crate::app::{App, AppError};
use crate::infra::Id;
use crate::web::dashboard::modules::base::{Content, page};
use crate::web::errors::WebResult;

#[derive(Deserialize)]
pub struct OrdersQuery {
    fragment: Option<String>,
    search: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
    user_id: Option<Id>,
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
        Some("confirm_order") => {
            let Some(user_id) = query.user_id else {
                return Err(AppError::from("user_id is required"))?;
            };

            let user = app.auth.users.get_one_associated(&org.id, &user_id).await?;
            Ok(views::confirm_order(&user))
        }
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

#[derive(Deserialize)]
pub struct CreateUserForOrderForm {
    pub name: String,
    pub email: String,
}

#[post("/orders/users")]
pub async fn create_user_for_order(
    app: Data<App>,
    org: ReqData<Organization>,
    form: Form<CreateUserForOrderForm>,
) -> WebResult<Markup> {
    let user = app
        .auth
        .users
        .sync_and_associate_with_organization(&org.id, &form.name, &form.email)
        .await?;

    Ok(views::confirm_order(&user))
}

#[derive(Deserialize)]
pub struct CreateDraftOrderForm {
    pub user_id: Id,
}

#[post("/orders")]
pub async fn create_draft_order(
    app: Data<App>,
    org: ReqData<Organization>,
    form: Form<CreateDraftOrderForm>,
) -> WebResult<HttpResponse> {
    let order_id = app
        .store
        .orders
        .create_in_draft_status(&org.id, &form.user_id)
        .await?;

    Ok(HttpResponse::Ok()
        .insert_header(("HX-Location", format!("/dashboard/orders/{order_id}")))
        .finish())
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

#[get("/orders/products")]
pub async fn list_products(app: Data<App>, org: ReqData<Organization>) -> WebResult<Markup> {
    let products = app
        .store
        .products
        .get_published_by_organization_id(&org.id)
        .await?;
    Ok(views::product_list(&products))
}

#[derive(Deserialize)]
pub struct GetProductQuery {
    presentation_id: Option<Id>,
}

#[get("/orders/products/{product_id}")]
pub async fn get_product(
    app: Data<App>,
    org: ReqData<Organization>,
    product_id: Path<Id>,
    query: Query<GetProductQuery>,
) -> WebResult<Markup> {
    let product = app
        .store
        .products
        .get_one_published_by_id(&org.id, &product_id)
        .await?;

    let selected_presentation = query
        .presentation_id
        .map(|id| product.presentations.iter().find(|p| p.id == id))
        .flatten()
        .or(product.presentations.first());

    Ok(views::product_info(&product, selected_presentation))
}
