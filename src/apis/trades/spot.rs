/*
 * Handle all kinds of spot transaction
 */

use argus::errors::ArgusErr;
use async_trait::async_trait;

use crate::core::{
    dtos::{OrderRequest, OrderResponse},
    enums::CancelRestriction,
};

#[async_trait]
pub trait SpotOrder {
    async fn private_send_order_request(
        &self,
        order: OrderRequest,
    ) -> Result<OrderResponse, ArgusErr>;
    async fn cancel_order_request(
        &self,
        symbol: String,
        order_id: Option<String>,
        cancel_restriction: Option<CancelRestriction>,
    ) -> Result<OrderResponse, ArgusErr>;
}
