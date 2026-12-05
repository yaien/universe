use maud::{Markup, html};
use strum::IntoEnumIterator;

use crate::app::auth::{Role, Scope};
use crate::web::dashboard::modules::base::modal;

pub fn role_list(roles: &[Role], current_role: &Role) -> Markup {
    html! {
        #roles.container data-scope="roles" x-data="utils" {
            article {
                .body {
                    .actions {
                        button hx-get="/dashboard/roles?fragment=create" hx-target="#roles" hx-swap="append" { "Agregar" }
                    }
                    table {
                        thead {
                            tr {
                                th { "Nombre" }
                                th { "Email" }
                                th { "Alcance" }
                                th { "Acciones" }
                            }
                        }
                        tbody {
                            @for role in roles {
                                tr {
                                    td { (role.user_name) }
                                    td { (role.user_email) }
                                    td { (role.scope) }
                                    td {
                                        @if role.id != current_role.id && roles.len() > 1{
                                            button.danger hx-get=(format!("/dashboard/roles?fragment=delete&role_id={}", role.id)) hx-target="#roles" hx-swap="append" {
                                                i.fa-solid.fa-trash {}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                }
            }
            template x-for="toast in toasts" {
                .toast x-bind:class="toast.type" x-text="toast.text" {}
            }
        }
    }
}

pub fn create_role_form() -> Markup {
    modal(
        "Invitar nuevo miembro",
        html! {
            form hx-post="/dashboard/roles" hx-swap="outerHTML" {
                fieldset {
                    legend { "Correo" }
                    input type="email" name="email" placeholder="Correo" required {}
                }
                fieldset {
                    legend { "Alcance" }
                    select name="scope" required {
                        @for scope in Scope::iter() {
                            option value=(scope) { (scope) }
                        }
                    }
                }
                .actions {
                    button { "Invitar" }
                }
            }
        },
    )
}

pub fn create_role_message(org_url: &str, email: &str) -> Markup {
    html! {
        p.success {
            "Indicale a el usuario invitado a la organización que acceda con su cuenta de google asociada con el correo "
            b { (email) }
            " usando el siguiente enlace."
        }

        .invitation {
            .link { (format!("{}/dashboard", org_url)) }
            button.copy.clear x-on:click=(format!("clipboard('{}/dashboard')", org_url)) {
                i.fa-solid.fa-copy {}
            }
        }
    }
}

pub fn delete_role_form(role: &Role) -> Markup {
    modal(
        "Eliminar rol",
        html! {
            form hx-delete=(format!("/dashboard/roles/{}", role.id)) hx-target="#roles" hx-swap="outerHTML" {
                p {
                    center { "Estas seguro de eliminar a "  b { (role.user_name) } " de la organización?"}
                }
                .actions {
                    button.danger { "Eliminar" }
                }
            }
        },
    )
}
