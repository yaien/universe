use actix_web::web::ServiceConfig;

mod orders_handlers;
mod orders_views;

use orders_handlers::*;

pub fn configure(cfg: &mut ServiceConfig) {
    cfg.service(order_list)
        .service(create_user_for_order)
        .service(create_draft_order)
        .service(list_products)
        .service(get_product)
        .service(order_details)
        .service(cancel_order)
        .service(approve_order)
        .service(add_item);
}
