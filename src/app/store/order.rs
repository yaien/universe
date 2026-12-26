use crate::app::store::{Cart, Products};
use crate::app::{AppError, AppResult};
use crate::infra::{DbPool, Id};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::prelude::{FromRow, Type};
use sqlx::types::Json;
use std::collections::HashMap;
use std::sync::Arc;
use strum_macros::Display;
use uuid::Uuid;

#[derive(Type, Serialize, Display, PartialEq)]
pub enum OrderStatus {
    Pending,
    Approved,
    Cancelled,
    Draft,
}

#[derive(Type, Serialize)]
pub enum OrderProvider {
    Manual,
}

#[derive(FromRow, Serialize)]
pub struct Order {
    pub id: Id,
    pub uuid: String,
    pub organization_id: Id,
    pub cart_id: Option<Id>,
    pub form_submission_id: Id,
    pub user_id: Id,
    pub user_name: String,
    pub user_email: String,
    pub amount: f64,
    pub provider: OrderProvider,
    pub status: OrderStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,

    #[sqlx(json)]
    pub metadata: HashMap<String, String>,

    #[sqlx(skip)]
    pub items: Vec<OrderItem>,

    #[sqlx(skip)]
    pub form_submission_answers: Vec<OrderSubmissionAnswer>,
}

#[derive(FromRow, Serialize)]
pub struct OrderSubmissionAnswer {
    pub id: Id,
    pub name: String,
    pub label: String,
    pub value: String,
}

#[derive(FromRow, Serialize)]
pub struct OrderItem {
    pub id: Id,
    pub order_id: Id,
    pub product_id: Id,
    pub product_name: String,
    pub presentation_id: Id,
    pub presentation_name: String,
    pub first_presentation_content_file_id: Option<Id>,
    pub quantity: i32,
    pub price_per_unit: f64,
    pub total_price: f64,
}

pub struct Orders {
    pool: DbPool,
    products: Arc<Products>,
}

impl Orders {
    pub fn new(pool: DbPool, products: Arc<Products>) -> Self {
        Self { pool, products }
    }

    pub async fn create_in_draft_status(&self, org_id: &Id, user_id: &Id) -> AppResult<Id> {
        let meta: HashMap<String, String> = HashMap::new();

        sqlx::query(r#"INSERT INTO ORDERS (uuid, organization_id, user_id, status, provider, amount, metadata) VALUES ($1, $2, $3, $4, $5, $6, $7)"#)
            .bind(Uuid::now_v7().to_string())
            .bind(org_id)
            .bind(user_id)
            .bind(OrderStatus::Draft)
            .bind(OrderProvider::Manual)
            .bind(0.0)
            .bind(Json(meta))
            .execute(&self.pool)
            .await.map(|r| r.last_insert_rowid()).map_err(AppError::from)
    }

    pub async fn create_from_cart(&self, new_order: NewCartOrder) -> AppResult<Id> {
        let mut tx = self.pool.begin().await?;

        let order_id = sqlx::query(r#"
            INSERT INTO orders (uuid, organization_id, cart_id, form_submission_id, user_id, amount, provider, status, metadata)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        "#)
        .bind(Uuid::now_v7().to_string())
        .bind(new_order.organization_id)
        .bind(new_order.cart.id)
        .bind(new_order.form_submission_id)
        .bind(new_order.user_id)
        .bind(new_order.cart.total_price)
        .bind(new_order.provider)
        .bind(OrderStatus::Pending)
        .bind(Json(new_order.metadata))
        .execute(&mut *tx)
        .await
        .map(|r| r.last_insert_rowid())?;

        for item in &new_order.cart.items {
            if item.quantity > item.presentation_quantity {
                return Err(format!(
                    "la cantidad solicitida de {} excede la cantidad disponible en la presentación",
                    item.product_id
                ))?;
            }

            sqlx::query(r#"
                INSERT INTO order_items (order_id, product_id, presentation_id, quantity, price_per_unit, total_price)
                VALUES ($1, $2, $3, $4, $5, $6)
            "#)
            .bind(order_id)
            .bind(item.product_id)
            .bind(item.presentation_id)
            .bind(item.quantity)
            .bind(item.presentation_price)
            .bind(item.total_price)
            .execute(&mut *tx)
            .await?;

            sqlx::query("UPDATE presentations SET quantity = quantity - $1 WHERE id = $2")
                .bind(item.quantity)
                .bind(item.presentation_id)
                .execute(&mut *tx)
                .await?;
        }

        tx.commit().await?;

        Ok(order_id)
    }

    async fn preload(&self, order: &mut Order) -> AppResult<()> {
        order.items = sqlx::query_as(
            r#"
                SELECT o.*, c.file_id AS first_presentation_content_file_id, p.name AS presentation_name, pr.name AS product_name FROM order_items o
                JOIN contents c on c.presentation_id = o.presentation_id
                JOIN presentations p on p.id = o.presentation_id
                JOIN products pr on pr.id = o.product_id
                WHERE o.order_id = $1 and c.number = 0
            "#,
        )
        .bind(&order.id)
        .fetch_all(&self.pool)
        .await?;

        order.form_submission_answers = sqlx::query_as(
            r#"
                SELECT fa.id, fa.value, ff.name, ff.label
                FROM form_submission_answers fa
                JOIN form_fields ff on ff.id = fa.field_id
                WHERE fa.submission_id = $1 and fa.deleted_at is null
            "#,
        )
        .bind(&order.form_submission_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_by_organization_id_and_id(
        &self,
        organization_id: &Id,
        id: &Id,
    ) -> AppResult<Order> {
        let mut order = sqlx::query_as::<_, Order>(
            r#"
            SELECT o.*, u.name AS user_name, u.email AS user_email FROM orders o
            JOIN users u ON o.user_id = u.id
            WHERE organization_id = $1 AND o.id = $2
            "#,
        )
        .bind(organization_id)
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        self.preload(&mut order).await?;

        Ok(order)
    }

    pub async fn get_by_organization_id_and_user_id_and_id(
        &self,
        organization_id: &Id,
        user_id: &Id,
        id: &Id,
    ) -> AppResult<Order> {
        let mut order = sqlx::query_as::<_, Order>(
            r#"
            SELECT o.*, u.name AS user_name, u.email AS user_email FROM orders o
            JOIN users u ON o.user_id = u.id
            WHERE organization_id = $1 AND o.user_id = $2 AND o.id = $3
            "#,
        )
        .bind(organization_id)
        .bind(user_id)
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        self.preload(&mut order).await?;

        Ok(order)
    }

    pub async fn get_by_organization_id(&self, org_id: &Id) -> AppResult<Vec<Order>> {
        let orders = sqlx::query_as::<_, Order>(
            r#"
            SELECT o.*, u.name AS user_name, u.email AS user_email FROM orders o
            JOIN users u ON o.user_id = u.id WHERE o.organization_id = $1
            "#,
        )
        .bind(org_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(orders)
    }

    pub async fn cancel(&self, org_id: &Id, order_id: &Id) -> AppResult<()> {
        let order = self.get_by_organization_id_and_id(org_id, order_id).await?;

        if order.status != OrderStatus::Pending {
            return Err("Cannot approve a non-pending order")?;
        }

        let mut tx = self.pool.begin().await?;

        for item in order.items {
            sqlx::query("UPDATE presentations SET quantity = quantity + $1 where id = $2")
                .bind(item.quantity)
                .bind(item.presentation_id)
                .execute(&mut *tx)
                .await?;
        }

        sqlx::query(
            "UPDATE orders SET status = $1, updated_at = $2 WHERE organization_id = $3 AND id = $4",
        )
        .bind(OrderStatus::Cancelled)
        .bind(Utc::now())
        .bind(org_id)
        .bind(order_id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(())
    }

    pub async fn approve(&self, org_id: &Id, order_id: &Id) -> AppResult<()> {
        let order = self.get_by_organization_id_and_id(org_id, order_id).await?;

        if order.status != OrderStatus::Pending {
            return Err("Cannot cancel a non-pending order")?;
        }

        sqlx::query(
            "UPDATE orders SET status = $1, updated_at = $2 WHERE organization_id = $3 AND id = $4",
        )
        .bind(OrderStatus::Approved)
        .bind(Utc::now())
        .bind(org_id)
        .bind(order_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_by_organization_id_and_user_id(
        &self,
        organization_id: Id,
        user_id: Id,
    ) -> AppResult<Vec<Order>> {
        let orders = sqlx::query_as::<_, Order>(
            r#"
            SELECT o.*, u.name AS user_name, u.email AS user_email FROM orders o
            JOIN users u ON o.user_id = u.id
            WHERE o.organization_id = $1 AND o.user_id = $2
            "#,
        )
        .bind(organization_id)
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(orders)
    }

    pub async fn add_item_to_draft(&self, new_item: NewOrderItem<'_>) -> AppResult<()> {
        let order = self
            .get_by_organization_id_and_id(new_item.org_id, new_item.order_id)
            .await?;

        if order.status != OrderStatus::Draft {
            return Err("La orden de pago no está en estado de borrador")?;
        }

        let product = self
            .products
            .get_one_published_by_id(new_item.org_id, new_item.product_id)
            .await?;

        let Some(presentation) = product
            .presentations
            .iter()
            .find(|p| p.id == *new_item.presentation_id)
        else {
            return Err("No se encontró la presentación")?;
        };

        if order
            .items
            .iter()
            .any(|i| i.product_id == product.id && i.presentation_id == presentation.id)
        {
            return Err("El producto y la presentación ya está en la orden")?;
        }

        sqlx::query(r#"
            INSERT INTO order_items (order_id, product_id, presentation_id, quantity, price_per_unit, total_price)
            VALUES ($1, $2, $3, $4, $5, $6)
        "#)
        .bind(order.id)
        .bind(product.id)
        .bind(presentation.id)
        .bind(new_item.quantity)
        .bind(presentation.price)
        .bind(new_item.value)
        .execute(&self.pool)
        .await?;

        sqlx::query(r#"
            UPDATE orders set amount = (SELECT SUM(total_price) FROM order_items WHERE order_id = $1), updated_at = $2
            WHERE id = $1
        "#)
        .bind(order.id)
        .bind(Utc::now())
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

pub struct NewCartOrder {
    pub organization_id: Id,
    pub cart: Cart,
    pub form_submission_id: Id,
    pub user_id: Id,
    pub provider: OrderProvider,
    pub metadata: HashMap<String, String>,
}

pub struct NewOrderItem<'a> {
    pub org_id: &'a Id,
    pub product_id: &'a Id,
    pub presentation_id: &'a Id,
    pub order_id: &'a Id,
    pub quantity: u32,
    pub value: u32,
}
