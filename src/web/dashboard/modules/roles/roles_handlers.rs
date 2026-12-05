use std::time::Duration;

use actix_web::web::{Data, Form, Path, Query, ReqData};
use actix_web::{HttpRequest, delete, get, post};
use chrono::Utc;
use maud::{Markup, html};
use serde::Deserialize;

use crate::app::auth::{Organization, Role, Scope};
use crate::app::{App, AppError};
use crate::infra::Id;
use crate::web::dashboard::modules::base::{Content, Variant, page, toast};
use crate::web::errors::WebResult;

use super::roles_views as views;

#[derive(Deserialize)]
pub struct GetRolesQuery {
    fragment: Option<String>,
    role_id: Option<Id>,
}

#[get("/roles")]
pub async fn get_roles(
    app: Data<App>,
    org: ReqData<Organization>,
    current_role: ReqData<Role>,
    req: HttpRequest,
    query: Query<GetRolesQuery>,
) -> WebResult<Markup> {
    let roles = app.auth.roles.get_by_org_id(&org.id).await?;

    match query.fragment.as_deref() {
        Some("create") => {
            return Ok(views::create_role_form());
        }
        Some("delete") => {
            let Some(role_id) = query.role_id else {
                return Err(AppError::from(
                    "el id de usuario es requerido para eliminar un rol",
                ))?;
            };

            let role = app
                .auth
                .roles
                .get_one_org_id_and_id(&org.id, &role_id)
                .await?;

            Ok(views::delete_role_form(&role))
        }
        _ => Ok(page(&Content {
            title: "Roles",
            path: req.path(),
            org: &org,
            role: &current_role,
            content: views::role_list(&roles, &current_role),
        })),
    }
}

#[derive(Deserialize)]
pub struct CreateRoleForm {
    email: String,
    scope: Scope,
}

#[post("/roles")]
pub async fn create_role(
    app: Data<App>,
    org: ReqData<Organization>,
    form: Form<CreateRoleForm>,
) -> WebResult<Markup> {
    let expires_at = Utc::now() + Duration::from_hours(6);
    app.auth
        .invitations
        .create(&org.id, &form.email, &expires_at, &form.scope)
        .await?;
    Ok(views::create_role_message(&org.url, &form.email))
}

#[delete("/roles/{role_id}")]
pub async fn delete_role(
    app: Data<App>,
    org: ReqData<Organization>,
    current_role: ReqData<Role>,
    target_role_id: Path<Id>,
) -> WebResult<Markup> {
    app.auth
        .roles
        .delete(&org.id, &current_role, &target_role_id)
        .await?;

    let roles = app.auth.roles.get_by_org_id(&org.id).await?;

    Ok(html! {
        (views::role_list(&roles, &current_role))
        (toast("El rol ha sido eliminado correctamente", Variant::Primary))
    })
}
