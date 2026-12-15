use std::collections::HashMap;

use chrono::Utc;
use serde::Serialize;
use slug::slugify;
use sqlx::QueryBuilder;
use sqlx::prelude::FromRow;

use crate::app::AppError;
use crate::infra::{DbPool, Id};

use super::{Content, Presentation};

#[derive(FromRow, Serialize)]
pub struct Product {
    pub id: Id,
    pub name: String,
    pub slug: String,
    pub published: bool,

    #[sqlx(skip)]
    pub presentations: Vec<Presentation>,
}

pub struct Products {
    db: DbPool,
}

impl Products {
    pub fn new(db: DbPool) -> Self {
        Self { db }
    }

    pub async fn create(&self, organization_id: &Id, name: &str) -> Result<Id, AppError> {
        if name.is_empty() {
            return Err(AppError::Message(
                "el nombre de el producto no puede estar vacio".into(),
            ));
        }

        let slug = slugify(name);

        let exists: bool = sqlx::query_scalar(
            "select count(*) > 0 from products where organization_id = $1 and slug = $2 and deleted_at is null",
        )
        .bind(organization_id)
        .bind(&slug)
        .fetch_one(&self.db)
        .await?;

        if exists {
            return Err(AppError::Message(
                "el nombre de el producto ya existe".into(),
            ));
        }

        let inserted_id =
            sqlx::query("insert into products(organization_id, name, slug) values ($1, $2, $3)")
                .bind(organization_id)
                .bind(name)
                .bind(&slug)
                .execute(&self.db)
                .await
                .map(|r| r.last_insert_rowid())?;

        Ok(inserted_id)
    }

    pub async fn get_one_by_organization_id_and_id(
        &self,
        organization_id: &Id,
        product_id: &Id,
    ) -> Result<Product, AppError> {
        let mut product = sqlx::query_as::<_, Product>(
            "select * from products where organization_id = $1 and id = $2 and deleted_at is null",
        )
        .bind(organization_id)
        .bind(product_id)
        .fetch_one(&self.db)
        .await?;

        self.preload(&mut product).await?;

        Ok(product)
    }

    pub async fn get_one_published_by_slug(
        &self,
        organization_id: &Id,
        slug: &str,
    ) -> Result<Product, AppError> {
        let mut product = sqlx::query_as::<_, Product>(
            "select * from products where organization_id = $1 and slug = $2 and deleted_at is null",
        )
        .bind(organization_id)
        .bind(slug)
        .fetch_one(&self.db)
        .await?;

        self.preload(&mut product).await?;

        Ok(product)
    }

    pub async fn get_one_published_by_id(
        &self,
        organization_id: &Id,
        product_id: &Id,
    ) -> Result<Product, AppError> {
        let mut product = sqlx::query_as::<_, Product>(
            "select * from products where organization_id = $1 and id = $2 and published = true and deleted_at is null",
        )
        .bind(organization_id)
        .bind(product_id)
        .fetch_one(&self.db)
        .await?;

        self.preload(&mut product).await?;

        Ok(product)
    }

    async fn preload(&self, product: &mut Product) -> Result<(), AppError> {
        product.presentations = sqlx::query_as::<_, Presentation>(
            "select * from presentations where product_id = $1 and deleted_at is null order by number",
        )
        .bind(&product.id)
        .fetch_all(&self.db)
        .await?;

        let contents = QueryBuilder::new(
                 "select c.*, f.preset as file_preset from contents c join files f on f.id = c.file_id where c.presentation_id in ",
            ).push_tuples(&product.presentations, |mut b, p| {
                b.push_bind(p.id);
            })
            .push(" order by number")
            .build_query_as::<Content>()
            .fetch_all(&self.db).await?;

        let mut presentations_map = {
            let mut map = HashMap::new();
            for presentation in product.presentations.iter_mut() {
                map.insert(presentation.id, presentation);
            }
            map
        };

        for content in contents {
            if let Some(presentation) = presentations_map.get_mut(&content.presentation_id) {
                presentation.contents.push(content);
            }
        }

        Ok(())
    }

    pub async fn get_by_organization_id(
        &self,
        organization_id: &Id,
    ) -> Result<Vec<Product>, AppError> {
        let mut products = sqlx::query_as::<_, Product>(
            "select * from products where organization_id = $1 and deleted_at is null",
        )
        .bind(organization_id)
        .fetch_all(&self.db)
        .await?;

        self.preload_many(&mut products).await?;

        Ok(products)
    }

    pub async fn get_published_by_organization_id(
        &self,
        organization_id: &Id,
    ) -> Result<Vec<Product>, AppError> {
        let mut products = sqlx::query_as::<_, Product>(
            "select * from products where organization_id = $1 and deleted_at is null and published = true",
        )
        .bind(organization_id)
        .fetch_all(&self.db)
        .await?;

        self.preload_many(&mut products).await?;

        Ok(products)
    }

    async fn preload_many(&self, products: &mut Vec<Product>) -> Result<(), AppError> {
        let mut presentations = QueryBuilder::new(
            "select * from presentations where deleted_at is null and product_id in ",
        )
        .push_tuples(&mut *products, |mut b, p| {
            b.push_bind(p.id);
        })
        .push(" order by number")
        .build_query_as::<Presentation>()
        .fetch_all(&self.db)
        .await?;

        let contents = QueryBuilder::new(
            r#"
                select c.*, f.preset as file_preset
                from contents c
                join files f on f.id = c.file_id
                where c.presentation_id in
            "#,
        )
        .push_tuples(&presentations, |mut b, p| {
            b.push_bind(p.id);
        })
        .push(" order by number")
        .build_query_as::<Content>()
        .fetch_all(&self.db)
        .await?;

        let mut presentations_map: HashMap<Id, &mut Presentation> =
            presentations.iter_mut().map(|p| (p.id, p)).collect();

        for content in contents {
            if let Some(presentation) = presentations_map.get_mut(&content.presentation_id) {
                presentation.contents.push(content);
            }
        }

        let mut products_map: HashMap<Id, &mut Product> =
            products.iter_mut().map(|p| (p.id, p)).collect();

        for presentation in presentations {
            if let Some(product) = products_map.get_mut(&presentation.product_id) {
                product.presentations.push(presentation);
            }
        }

        Ok(())
    }

    pub async fn update(
        &self,
        organization_id: &Id,
        product_id: &Id,
        name: &str,
        published: &bool,
    ) -> Result<(), AppError> {
        let slug = slugify(name);

        let res = sqlx::query("update products set name = $1, slug = $2, published = $3, updated_at = $4 where id = $5 and organization_id = $6 and deleted_at is null")
            .bind(name)
            .bind(slug)
            .bind(published)
            .bind(Utc::now())
            .bind(product_id)
            .bind(organization_id)
            .execute(&self.db)
            .await?;

        if res.rows_affected() == 0 {
            return Err("no se pudo actualizar el producto")?;
        }

        Ok(())
    }

    pub async fn delete(&self, organization_id: &Id, product_id: &Id) -> Result<(), AppError> {
        let res = sqlx::query("update products set deleted_at = $1 where id = $2 and organization_id = $3 and deleted_at is null")
            .bind(Utc::now())
            .bind(&product_id)
            .bind(&organization_id)
            .execute(&self.db)
            .await?;

        if res.rows_affected() == 0 {
            return Err("no se pudo eliminar el producto")?;
        }

        Ok(())
    }
}
