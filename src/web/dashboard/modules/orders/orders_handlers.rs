use actix_web::web::{Data, Form, Path, Query, ReqData};
use actix_web::{HttpRequest, HttpResponse, get, post};
use maud::Markup;
use serde::Deserialize;

use super::orders_views as views;
use crate::app::auth::{Organization, Role};
use crate::app::store::NewOrderItem;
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

#[derive(Deserialize)]
pub struct OrderDetailsQuery {
    pub fragment: Option<String>,
}

#[get("/orders/{order_id}")]
pub async fn order_details(
    app: Data<App>,
    org: ReqData<Organization>,
    role: ReqData<Role>,
    req: HttpRequest,
    order_id: Path<Id>,
    query: Query<OrderDetailsQuery>,
) -> WebResult<Markup> {
    let order = app
        .store
        .orders
        .get_by_organization_id_and_id(&org.id, &order_id)
        .await?;

    let content = match query.fragment.as_deref() {
        Some("items") => views::order_item_list(&order),
        _ => page(&Content {
            title: "Detalles de Orden de Pago",
            path: req.path(),
            org: &org,
            role: &role,
            content: views::order_details(order),
        }),
    };

    Ok(content)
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

#[get("/orders/{order_id}/products")]
pub async fn list_products(
    app: Data<App>,
    org: ReqData<Organization>,
    order_id: Path<Id>,
) -> WebResult<Markup> {
    let products = app
        .store
        .products
        .get_published_by_organization_id(&org.id)
        .await?;

    let order = app
        .store
        .orders
        .get_by_organization_id_and_id(&org.id, &order_id)
        .await?;

    Ok(views::product_list(&order, &products))
}

#[derive(Deserialize)]
pub struct GetProductQuery {
    presentation_id: Option<Id>,
}

#[get("/orders/{order_id}/products/{product_id}")]
pub async fn get_product(
    app: Data<App>,
    org: ReqData<Organization>,
    path: Path<(Id, Id)>,
    query: Query<GetProductQuery>,
) -> WebResult<Markup> {
    let (order_id, product_id) = path.into_inner();

    let order = app
        .store
        .orders
        .get_by_organization_id_and_id(&org.id, &order_id)
        .await?;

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

    Ok(views::product_info(&order, &product, selected_presentation))
}

#[derive(Deserialize)]
pub struct AddItemForm {
    product_id: Id,
    presentation_id: Id,
    quantity: u32,
    value: u32,
}

#[post("/orders/{order_id}/items")]
pub async fn add_item(
    app: Data<App>,
    org: ReqData<Organization>,
    order_id: Path<Id>,
    form: Form<AddItemForm>,
) -> WebResult<Markup> {
    app.store
        .orders
        .add_item_to_draft(NewOrderItem {
            org_id: &org.id,
            order_id: &order_id,
            product_id: &form.product_id,
            presentation_id: &form.presentation_id,
            quantity: form.quantity,
            value: form.value,
        })
        .await?;

    let order = app
        .store
        .orders
        .get_by_organization_id_and_id(&org.id, &order_id)
        .await?;

    Ok(views::order_details(order))
}
