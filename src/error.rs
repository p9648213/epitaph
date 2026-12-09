use std::fmt;

use wgpu::{RequestAdapterError, RequestDeviceError};
use winit::error::EventLoopError;

#[derive(Debug)]
pub enum AppError {
    RequestAdapterError(RequestAdapterError),
    RequestDeviceError(RequestDeviceError),
    EventLoopError(EventLoopError),
    LostDevice,
}

impl std::error::Error for AppError {}

impl From<RequestAdapterError> for AppError {
    fn from(value: RequestAdapterError) -> Self {
        Self::RequestAdapterError(value)
    }
}

impl From<RequestDeviceError> for AppError {
    fn from(value: RequestDeviceError) -> Self {
        Self::RequestDeviceError(value)
    }
}

impl From<EventLoopError> for AppError {
    fn from(value: EventLoopError) -> Self {
        Self::EventLoopError(value)
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::RequestAdapterError(request_adapter_error) => {
                write!(f, "{request_adapter_error}")
            }
            AppError::RequestDeviceError(request_device_error) => {
                write!(f, "{request_device_error}")
            }
            AppError::LostDevice => {
                write!(f, "Lost device")
            }
            AppError::EventLoopError(event_loop_error) => {
                write!(f, "{event_loop_error}")
            }
        }
    }
}
