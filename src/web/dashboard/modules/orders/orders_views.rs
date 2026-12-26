use maud::{Markup, html};
use serde_json::json;

use crate::app::auth::User;
use crate::app::store::{Order, OrderStatus, Presentation, Product};
use crate::web::dashboard::modules::base::modal;

pub fn order_list(orders: &[Order]) -> Markup {
    html!(
        .container data-scope="orders" x-data="utils" {
            article {
                .body {
                    .toolbar {
                        fieldset {
                            input type="search"
                                placeholder="Buscar..."
                                name="search"
                                // hx-get="/dashboard/orders"
                                //hx-trigger="input changed delay:500ms"
                                // hx-target="#results"
                                {}
                        }
                        button hx-get="/dashboard/orders?fragment=create" hx-target="closest .container" hx-swap="append"  { "Agregar" }
                    }

                    table {
                        thead {
                            tr {
                                th { "ID" }
                                th { "Nombre"}
                                th { "Correo"}
                                th { "Monto" }
                                th { "Fecha de Actualización" }
                                th { "Estado" }
                            }
                        }
                        tbody #results {
                            (order_list_rows(orders))
                        }
                    }
                }
            }
        }
    )
}

pub fn create_order(users_limit: &u32) -> Markup {
    modal(
        "Crear Orden",
        html!(
            #create {
               (user_search(users_limit))
            }
        ),
    )
}

pub fn create_user() -> Markup {
    html!(
        form hx-post="/dashboard/orders/users" hx-target="#create" {
            fieldset {
                legend { "Nombre" }
                input type="text" name="name" placeholder="Nombre" required {}
            }
            fieldset {
                legend { "Correo" }
                input type="email" name="email" placeholder="Correo" required {}
            }
            .actions {
                button type="button" hx-get="/dashboard/orders?fragment=search" hx-target="#create" { "Volver" }
                button type="submit" { "Crear" }
            }
        }
    )
}

pub fn user_search(users_limit: &u32) -> Markup {
    html!(
        .toolbar {
            fieldset {
                input
                    type="search"
                    name="search"
                    placeholder="Buscar usuario..."
                    hx-get=(format!("/dashboard/orders?fragment=users&limit={users_limit}"))
                    hx-trigger="input changed delay:500ms"
                    hx-target="#users" {}
            }
            button hx-get="/dashboard/orders?fragment=create_user" hx-target="#create" { "Agregar" }
        }
        ul.list #users hx-trigger="load" hx-get="/dashboard/orders?fragment=users"{

        }
    )
}

pub fn user_list(users: &[User]) -> Markup {
    html!(
        @for user in users {
            li.item.detail hx-get=(format!("/dashboard/orders?fragment=confirm_order&user_id={}", user.id)) hx-target="#create" {
                span { (user.name) }
                span.right { (user.email) }
            }
        }

    )
}

pub fn confirm_order(user: &User) -> Markup {
    html!(
        form hx-post="/dashboard/orders" hx-target="#create" {
            p {
                center { "Deseas crear una orden de pago para " strong { (user.name)  " (" (user.email) ")" } "?" }
            }
            input type="hidden" name="user_id" value=(user.id) {}
            .actions {
                button type="button" hx-get="/dashboard/orders?fragment=search" hx-target="#create" { "Volver" }
                button type="submit" { "Confirmar" }
            }
        }
    )
}

pub fn order_list_rows(orders: &[Order]) -> Markup {
    html!(
        @for order in orders {
            tr {
                td { (order.id) }
                td { (order.user_name) }
                td { (order.user_email) }
                td x-text=(format!("currency({})", order.amount)) { (order.amount) }
                td x-text=(format!("date('{}')", order.updated_at)) { (order.updated_at) }
                td { (order.status) }
                td { a.clear role="button" hx-boost="true" href=(format!("/dashboard/orders/{}", order.id)) { "Ver" } }
            }
        }
    )
}

pub fn order_details(order: Order) -> Markup {
    html!(
        .container #order data-scope="order" x-data="utils" {
            .info {
                article #order_info {
                    (order_info(&order))
                }
                @if order.form_submission_answers.len() > 0 {
                    article {
                        .body {
                            h3 { "Información Adicional" }
                            ul {
                                @for answer in &order.form_submission_answers {
                                    li.item {
                                        span { (answer.label) }
                                        span { (answer.value) }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            .items {
                article {
                    .body {
                        h3 { "Items" }
                        #items {
                            (order_item_list(&order))
                        }
                    }
                }
            }
        }
    )
}

pub fn order_info(order: &Order) -> Markup {
    html! {
        .body {
            h3 { "Detalles de Orden" }
            ul.list {
                li.item {
                    span { "ID" }
                    span { (order.id) }
                }
                li.item {
                    span { "Nombre" }
                    span { (order.user_name) }
                }
                li.item {
                    span { "Email" }
                    span { (order.user_email) }
                }
                li.item {
                    span { "Monto" }
                    span x-text=(format!("currency({})", order.amount)) { (order.amount) }
                }
                li.item {
                    span { "Fecha de Creación" }
                    span x-text=(format!("date('{}')", order.created_at)) { (order.created_at) }
                }
                li.item {
                    span { "Fecha de Actualización" }
                    span x-text=(format!("date('{}')", order.updated_at)) { (order.updated_at) }
                }
                li.item {
                    span { "Estado" }
                    span { (order.status) }
                }
            }
            @if order.status == OrderStatus::Pending {
                .actions {
                    button.danger hx-post=(format!("/dashboard/orders/{}/cancel", order.id)) hx-target="#order_info" { "Cancelar" }
                    button hx-post=(format!("/dashboard/orders/{}/approve", order.id)) hx-target="#order_info" { "Aprobar" }
                }
            }
        }
    }
}

pub fn order_item_list(order: &Order) -> Markup {
    html!(
        ul.list {
            @for item in &order.items {
                li.item {
                    @if let Some(first_presentation_content_file_id) = item.first_presentation_content_file_id {
                        img src=(format!("/assets/dynamic/files/{}", first_presentation_content_file_id)) alt="" {}
                    } @else {
                        .thumbnail {
                            i.fa-solid.fa-image {}
                        }
                    }
                    ul.list.compact.no-border.text {
                        li.item {
                            span { "Producto" }
                            span {(item.product_name) }
                        }
                        li.item {
                            span { "Presentación" }
                            span {(item.presentation_name) }
                        }
                        li.item {
                            span { "Precio Individual" }
                            span x-text=(format!("currency({})", item.price_per_unit)) {}
                        }
                        li.item {
                            span { "Cantidad" }
                            span  {(item.quantity) }
                        }
                        li.item {
                            span { "Precio Total" }
                            span x-text=(format!("currency({})", item.total_price)) {}
                        }

                    }
                }
            }
        }
        @if order.status == OrderStatus::Draft {
            center {
                button hx-get=(format!("/dashboard/orders/{}/products", order.id)) hx-target="#items" { "Agregar" }
            }
        }
    )
}

pub fn product_list(order: &Order, products: &[Product]) -> Markup {
    html!(
        .products {
            fieldset {
                input type="search" placeholder="Buscar producto..." {}
            }
            .grid {
                @for product in products {
                    .product hx-get=(format!("/dashboard/orders/{}/products/{}", order.id, product.id)) hx-target="#items" {
                        (product_image(&product.presentations.first()))
                        div { (product.name) }
                    }
                }
            }
            .actions {
                button hx-get=(format!("/dashboard/orders/{}?fragment=items", order.id)) hx-target="#items" { "Volver" }
            }
        }
    )
}

pub fn product_image(presentation: &Option<&Presentation>) -> Markup {
    html!(
        @if let Some(content) = presentation.and_then(|p| p.contents.first()) {
            img src=(format!("/assets/dynamic/files/{}", content.file_id)) {}
        } @else {
            .placeholder {}
        }
    )
}

pub fn product_info(
    order: &Order,
    product: &Product,
    selected_presentation: Option<&Presentation>,
) -> Markup {
    html!(
        .product {
            (product_image(&selected_presentation))
            div { (product.name) }
        }

        @if let Some(selected_presentation) = selected_presentation {
            form
                x-data=(json!({ "unit_price": selected_presentation.price }))
                hx-post=(format!("/dashboard/orders/{}/items", order.id))
                hx-target="#order"
                hx-swap="outerHTML" {

                fieldset {
                    legend { "Presentación"}
                    select
                        name="presentation_id"
                        hx-trigger="change changed"
                        hx-target="#items"
                        hx-get=(format!("/dashboard/orders/{}/products/{}", order.id, product.id)) {

                        @for presentation in &product.presentations {
                            @let selected = (selected_presentation.id == presentation.id).then_some("selected");
                            option value=(presentation.id) selected=[selected] {
                                (presentation.name)
                            }
                        }
                    }
                }
                fieldset {
                    legend { "Cantidad" }
                    select name="quantity" x-on:change="$refs.value.value = $event.target.value * unit_price" {
                        @for x in 1..selected_presentation.quantity {
                            option value=(x) { (x) }
                        }
                    }
                }
                fieldset {
                    legend { "Valor" }
                    input name="value" type="number" x-ref="value" min="0"  required value=(selected_presentation.price) {}
                }

                input type="hidden" name="product_id" value=(product.id) {}

                .actions {
                    button type="button" hx-get=(format!("/dashboard/orders/{}/products", order.id)) hx-target="#items" { "Volver" }
                    button { "Agregar" }
                }
            }
        }

    )
}
