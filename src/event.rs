use anyhow::anyhow;

use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde::Deserialize;

use crate::{
    database::PostgresDB,
    error_handling::{empty_string_as_none, AppError, CustomResponse},
    responses::{DepositResponse, Origin, Response, TransferResponse, WithdrawResponse},
};
use bigdecimal::{BigDecimal, ToPrimitive};
use std::sync::Arc;

#[derive(Debug, Deserialize)]
pub struct EventParams {
    #[serde(default, deserialize_with = "empty_string_as_none")]
    r#type: Option<String>,
    origin: Option<String>,
    destination: Option<String>,
    amount: Option<f32>,
}

pub async fn reset(State(state): State<Arc<PostgresDB>>) -> impl IntoResponse {
    state.reset().unwrap();
    (StatusCode::OK, "OK")
}

pub async fn event(
    State(state): State<Arc<PostgresDB>>,
    Json(payload): Json<EventParams>,
) -> impl IntoResponse {
    let _type = payload.r#type;
    let origin = payload.origin.unwrap_or_default();
    let destination = payload.destination.unwrap_or_default();
    let amount = BigDecimal::from_f64(payload.amount.unwrap_or_default() as f64).unwrap_or_default();

    if let Some(t) = _type {
        match t.as_str() {
            "deposit" => {
                let balance = state.deposit(destination.as_str(), amount).unwrap_or_default();
                let deposit = Origin {
                    id: destination,
                    balance: balance.to_f32().unwrap_or(0.0),
                };

                let response = DepositResponse {
                    destination: deposit,
                };

                return Ok(CustomResponse {
                    status: StatusCode::CREATED,
                    body: Response::Deposit(response),
                });
            }
            "withdraw" => {
                let result = state.withdraw(origin.as_str(), amount);
                if let Ok(balance) = result {
                    let origin = Origin {
                        id: origin,
                        balance: balance.to_f32().unwrap_or(0.0),
                    };

                    let response = WithdrawResponse { origin };

                    return Ok(CustomResponse {
                        status: StatusCode::CREATED,
                        body: Response::Withdraw(response),
                    });
                } else {
                    return Ok(CustomResponse {
                        status: StatusCode::NOT_FOUND,
                        body: Response::Default(0.0),
                    });
                }
            }
            "transfer" => {
                let result = state
                    .transfer(origin.as_str(), destination.as_str(), amount);

                if result.is_ok() {
                    let origin_balance = state.balance(origin.as_str()).unwrap_or_default();
                    let origin = Origin {
                        id: origin.to_string(),
                        balance: origin_balance.to_f32().unwrap_or(0.0),
                    };
                    let destination_balance = state.balance(destination.as_str()).unwrap_or_default();
                    let destination = Origin {
                        id: destination.to_string(),
                        balance: destination_balance.to_f32().unwrap_or(0.0),
                    };

                    let response = TransferResponse {
                        origin,
                        destination,
                    };

                    return Ok(CustomResponse {
                        status: StatusCode::CREATED,
                        body: Response::Transfer(response),
                    });
                }
            }
            _ => return Err(AppError::from(anyhow!(""))),
        }
    }

    Ok(CustomResponse {
        status: StatusCode::NOT_FOUND,
        body: Response::Default(0.0),
    })
}
