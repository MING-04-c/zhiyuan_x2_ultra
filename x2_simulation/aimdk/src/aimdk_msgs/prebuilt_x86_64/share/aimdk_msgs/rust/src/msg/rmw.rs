#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CurrentVersion() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__CurrentVersion__init(msg: *mut CurrentVersion) -> bool;
    fn aimdk_msgs__msg__CurrentVersion__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CurrentVersion>, size: usize) -> bool;
    fn aimdk_msgs__msg__CurrentVersion__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CurrentVersion>);
    fn aimdk_msgs__msg__CurrentVersion__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CurrentVersion>, out_seq: *mut rosidl_runtime_rs::Sequence<CurrentVersion>) -> bool;
}

// Corresponds to aimdk_msgs__msg__CurrentVersion
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// ------------------------------------------------------------------------------------
/// 机上资源的当前版本的数据类型定义
/// ------------------------------------------------------------------------------------
/// 资源版本号

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CurrentVersion {

    // This member is not documented.
    #[allow(missing_docs)]
    pub version: rosidl_runtime_rs::String,

    /// 资源名称
    pub name: rosidl_runtime_rs::String,

    /// 资源路径
    pub files: rosidl_runtime_rs::Sequence<rosidl_runtime_rs::String>,

    /// 资源下载时间
    pub download_timestamp_seconds: u64,

}



impl Default for CurrentVersion {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__CurrentVersion__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__CurrentVersion__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CurrentVersion {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CurrentVersion__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CurrentVersion__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CurrentVersion__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CurrentVersion {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CurrentVersion where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/CurrentVersion";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CurrentVersion() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__RobotResource() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__RobotResource__init(msg: *mut RobotResource) -> bool;
    fn aimdk_msgs__msg__RobotResource__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RobotResource>, size: usize) -> bool;
    fn aimdk_msgs__msg__RobotResource__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RobotResource>);
    fn aimdk_msgs__msg__RobotResource__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RobotResource>, out_seq: *mut rosidl_runtime_rs::Sequence<RobotResource>) -> bool;
}

// Corresponds to aimdk_msgs__msg__RobotResource
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// ------------------------------------------------------------------------------------
/// 机上资源的数据结构
/// ------------------------------------------------------------------------------------
/// 资源key

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RobotResource {

    // This member is not documented.
    #[allow(missing_docs)]
    pub resource_key: rosidl_runtime_rs::String,

    /// 当前资源版本
    pub current_version: super::super::msg::rmw::CurrentVersion,

}



impl Default for RobotResource {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__RobotResource__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__RobotResource__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RobotResource {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__RobotResource__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__RobotResource__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__RobotResource__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RobotResource {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RobotResource where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/RobotResource";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__RobotResource() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__SlaveDevice() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__SlaveDevice__init(msg: *mut SlaveDevice) -> bool;
    fn aimdk_msgs__msg__SlaveDevice__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SlaveDevice>, size: usize) -> bool;
    fn aimdk_msgs__msg__SlaveDevice__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SlaveDevice>);
    fn aimdk_msgs__msg__SlaveDevice__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SlaveDevice>, out_seq: *mut rosidl_runtime_rs::Sequence<SlaveDevice>) -> bool;
}

// Corresponds to aimdk_msgs__msg__SlaveDevice
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// ------------------------------------------------------------------------------------
/// 群控从节点ip
/// ------------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SlaveDevice {

    // This member is not documented.
    #[allow(missing_docs)]
    pub ip: rosidl_runtime_rs::String,

}



impl Default for SlaveDevice {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__SlaveDevice__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__SlaveDevice__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SlaveDevice {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__SlaveDevice__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__SlaveDevice__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__SlaveDevice__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SlaveDevice {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SlaveDevice where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/SlaveDevice";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__SlaveDevice() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__QRCode() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__QRCode__init(msg: *mut QRCode) -> bool;
    fn aimdk_msgs__msg__QRCode__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<QRCode>, size: usize) -> bool;
    fn aimdk_msgs__msg__QRCode__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<QRCode>);
    fn aimdk_msgs__msg__QRCode__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<QRCode>, out_seq: *mut rosidl_runtime_rs::Sequence<QRCode>) -> bool;
}

// Corresponds to aimdk_msgs__msg__QRCode
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// --------------------------------------------------------------------------------------------------------------
/// 二维码的数据结构
/// --------------------------------------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct QRCode {
    /// -------------------------------------------------------------
    /// 二维码值
    pub code: i32,

    /// -------------------------------------------------------------
    /// 二维码位姿
    pub pose: geometry_msgs::msg::rmw::Pose,

}



impl Default for QRCode {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__QRCode__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__QRCode__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for QRCode {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__QRCode__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__QRCode__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__QRCode__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for QRCode {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for QRCode where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/QRCode";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__QRCode() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonRequest() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__CommonRequest__init(msg: *mut CommonRequest) -> bool;
    fn aimdk_msgs__msg__CommonRequest__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CommonRequest>, size: usize) -> bool;
    fn aimdk_msgs__msg__CommonRequest__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CommonRequest>);
    fn aimdk_msgs__msg__CommonRequest__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CommonRequest>, out_seq: *mut rosidl_runtime_rs::Sequence<CommonRequest>) -> bool;
}

// Corresponds to aimdk_msgs__msg__CommonRequest
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 请求头

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CommonRequest {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::RequestHeader,

}



impl Default for CommonRequest {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__CommonRequest__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__CommonRequest__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CommonRequest {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonRequest__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonRequest__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonRequest__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CommonRequest {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CommonRequest where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/CommonRequest";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonRequest() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonResponse() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__CommonResponse__init(msg: *mut CommonResponse) -> bool;
    fn aimdk_msgs__msg__CommonResponse__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CommonResponse>, size: usize) -> bool;
    fn aimdk_msgs__msg__CommonResponse__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CommonResponse>);
    fn aimdk_msgs__msg__CommonResponse__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CommonResponse>, out_seq: *mut rosidl_runtime_rs::Sequence<CommonResponse>) -> bool;
}

// Corresponds to aimdk_msgs__msg__CommonResponse
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 响应头

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CommonResponse {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::ResponseHeader,

    /// 响应状态码
    pub status: super::super::msg::rmw::CommonState,

    /// 响应消息
    pub message: rosidl_runtime_rs::String,

}



impl Default for CommonResponse {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__CommonResponse__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__CommonResponse__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CommonResponse {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonResponse__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonResponse__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonResponse__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CommonResponse {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CommonResponse where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/CommonResponse";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonResponse() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__CommonState__init(msg: *mut CommonState) -> bool;
    fn aimdk_msgs__msg__CommonState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CommonState>, size: usize) -> bool;
    fn aimdk_msgs__msg__CommonState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CommonState>);
    fn aimdk_msgs__msg__CommonState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CommonState>, out_seq: *mut rosidl_runtime_rs::Sequence<CommonState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__CommonState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CommonState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: i32,

}

impl CommonState {
    /// 未知
    pub const UNKNOWN: i32 = 0;

    /// 成功
    pub const SUCCESS: i32 = 1;

    /// 失败
    pub const FAILURE: i32 = 2;

    /// 中止
    pub const ABORTED: i32 = 3;

    /// 超时
    pub const TIMEOUT: i32 = 4;

    /// 无效
    pub const INVALID: i32 = 5;

    /// 手动
    pub const IN_MANUAL: i32 = 6;

    /// 未就绪
    pub const NOT_READY: i32 = 100;

    /// 等待中
    pub const PENDING: i32 = 200;

    /// 已创建
    pub const CREATED: i32 = 300;

    /// 运行中
    pub const RUNNING: i32 = 400;

}


impl Default for CommonState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__CommonState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__CommonState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CommonState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CommonState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CommonState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/CommonState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonState() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonTaskRequest() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__CommonTaskRequest__init(msg: *mut CommonTaskRequest) -> bool;
    fn aimdk_msgs__msg__CommonTaskRequest__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CommonTaskRequest>, size: usize) -> bool;
    fn aimdk_msgs__msg__CommonTaskRequest__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CommonTaskRequest>);
    fn aimdk_msgs__msg__CommonTaskRequest__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CommonTaskRequest>, out_seq: *mut rosidl_runtime_rs::Sequence<CommonTaskRequest>) -> bool;
}

// Corresponds to aimdk_msgs__msg__CommonTaskRequest
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 请求头

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CommonTaskRequest {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::RequestHeader,

    /// 任务ID
    pub task_id: u64,

}



impl Default for CommonTaskRequest {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__CommonTaskRequest__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__CommonTaskRequest__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CommonTaskRequest {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonTaskRequest__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonTaskRequest__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonTaskRequest__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CommonTaskRequest {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CommonTaskRequest where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/CommonTaskRequest";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonTaskRequest() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonTaskResponse() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__CommonTaskResponse__init(msg: *mut CommonTaskResponse) -> bool;
    fn aimdk_msgs__msg__CommonTaskResponse__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CommonTaskResponse>, size: usize) -> bool;
    fn aimdk_msgs__msg__CommonTaskResponse__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CommonTaskResponse>);
    fn aimdk_msgs__msg__CommonTaskResponse__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CommonTaskResponse>, out_seq: *mut rosidl_runtime_rs::Sequence<CommonTaskResponse>) -> bool;
}

// Corresponds to aimdk_msgs__msg__CommonTaskResponse
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 响应头

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CommonTaskResponse {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::ResponseHeader,

    /// 任务ID
    pub task_id: u64,

    /// 状态
    pub state: super::super::msg::rmw::CommonState,

}



impl Default for CommonTaskResponse {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__CommonTaskResponse__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__CommonTaskResponse__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CommonTaskResponse {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonTaskResponse__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonTaskResponse__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__CommonTaskResponse__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CommonTaskResponse {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CommonTaskResponse where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/CommonTaskResponse";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__CommonTaskResponse() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__MessageHeader() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__MessageHeader__init(msg: *mut MessageHeader) -> bool;
    fn aimdk_msgs__msg__MessageHeader__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<MessageHeader>, size: usize) -> bool;
    fn aimdk_msgs__msg__MessageHeader__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<MessageHeader>);
    fn aimdk_msgs__msg__MessageHeader__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<MessageHeader>, out_seq: *mut rosidl_runtime_rs::Sequence<MessageHeader>) -> bool;
}

// Corresponds to aimdk_msgs__msg__MessageHeader
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// World time stamp, which is expressed as seconds and nanoseconds.

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MessageHeader {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::rmw::Time,

    /// Transform frame with which this data is associated.
    pub frame_id: rosidl_runtime_rs::String,

    /// Message's consecutively increasing ID
    pub sequence: u32,

    /// Time of receive data, Measurement time stamp, which is expressed as seconds and nanoseconds.
    pub meas_stamp: builtin_interfaces::msg::rmw::Time,

}



impl Default for MessageHeader {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__MessageHeader__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__MessageHeader__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for MessageHeader {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__MessageHeader__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__MessageHeader__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__MessageHeader__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for MessageHeader {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for MessageHeader where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/MessageHeader";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__MessageHeader() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__RequestHeader() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__RequestHeader__init(msg: *mut RequestHeader) -> bool;
    fn aimdk_msgs__msg__RequestHeader__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RequestHeader>, size: usize) -> bool;
    fn aimdk_msgs__msg__RequestHeader__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RequestHeader>);
    fn aimdk_msgs__msg__RequestHeader__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RequestHeader>, out_seq: *mut rosidl_runtime_rs::Sequence<RequestHeader>) -> bool;
}

// Corresponds to aimdk_msgs__msg__RequestHeader
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// World time stamp, which is expressed as seconds and nanoseconds.

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RequestHeader {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::rmw::Time,

}



impl Default for RequestHeader {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__RequestHeader__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__RequestHeader__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RequestHeader {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__RequestHeader__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__RequestHeader__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__RequestHeader__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RequestHeader {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RequestHeader where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/RequestHeader";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__RequestHeader() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ResponseHeader() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__ResponseHeader__init(msg: *mut ResponseHeader) -> bool;
    fn aimdk_msgs__msg__ResponseHeader__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ResponseHeader>, size: usize) -> bool;
    fn aimdk_msgs__msg__ResponseHeader__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ResponseHeader>);
    fn aimdk_msgs__msg__ResponseHeader__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ResponseHeader>, out_seq: *mut rosidl_runtime_rs::Sequence<ResponseHeader>) -> bool;
}

// Corresponds to aimdk_msgs__msg__ResponseHeader
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// World time stamp, which is expressed as seconds and nanoseconds.

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ResponseHeader {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::rmw::Time,

    /// Return code, 0 for success, others for failure.
    pub code: i64,

}



impl Default for ResponseHeader {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__ResponseHeader__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__ResponseHeader__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ResponseHeader {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ResponseHeader__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ResponseHeader__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ResponseHeader__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ResponseHeader {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ResponseHeader where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/ResponseHeader";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ResponseHeader() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__FaceEmojiStatus() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__FaceEmojiStatus__init(msg: *mut FaceEmojiStatus) -> bool;
    fn aimdk_msgs__msg__FaceEmojiStatus__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<FaceEmojiStatus>, size: usize) -> bool;
    fn aimdk_msgs__msg__FaceEmojiStatus__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<FaceEmojiStatus>);
    fn aimdk_msgs__msg__FaceEmojiStatus__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<FaceEmojiStatus>, out_seq: *mut rosidl_runtime_rs::Sequence<FaceEmojiStatus>) -> bool;
}

// Corresponds to aimdk_msgs__msg__FaceEmojiStatus
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// Header 包含时间辍, trace_id、domain

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct FaceEmojiStatus {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,

    /// 表情文件的路径
    pub e_path: rosidl_runtime_rs::String,

    /// 当前一组表情的路径列表
    pub e_path_list: rosidl_runtime_rs::Sequence<rosidl_runtime_rs::String>,

    /// 表情id，可以为空
    pub e_id: u8,

    /// 播放模式，1-仅播放一次，2-循环播放
    pub mode: u8,

    /// 默认表情优先级为 0, 数值越大优先级越高
    pub priority: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub status: u8,

    /// 剩余时长，单位：毫秒；如果重复，会将剩余重复时间计算在内
    pub time_to_end_ms: f64,

    /// 当前活跃的显示层类型：0=idle, 1=video, 2=svga, 3=rgb, 4=image, 5=qr, 6=text
    pub display_type: u8,

    /// 关联触发本次状态变更的 RPC 调用 ID，用于调用方确认执行结果
    pub trace_id: rosidl_runtime_rs::String,

    /// 执行失败原因；0 表示无错误
    pub error_code: i32,

}

impl FaceEmojiStatus {
    /// 当前状态枚举：idle | start（仅广播一次）| running | finished（仅广播一次）| stopped（仅广播一次）
    pub const STATUS_IDLE: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const STATUS_START: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const STATUS_RUNNING: u8 = 2;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const STATUS_FINISHED: u8 = 3;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const STATUS_STOPPED: u8 = 4;

}


impl Default for FaceEmojiStatus {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__FaceEmojiStatus__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__FaceEmojiStatus__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for FaceEmojiStatus {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__FaceEmojiStatus__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__FaceEmojiStatus__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__FaceEmojiStatus__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for FaceEmojiStatus {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for FaceEmojiStatus where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/FaceEmojiStatus";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__FaceEmojiStatus() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AudioCapture() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__AudioCapture__init(msg: *mut AudioCapture) -> bool;
    fn aimdk_msgs__msg__AudioCapture__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<AudioCapture>, size: usize) -> bool;
    fn aimdk_msgs__msg__AudioCapture__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<AudioCapture>);
    fn aimdk_msgs__msg__AudioCapture__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<AudioCapture>, out_seq: *mut rosidl_runtime_rs::Sequence<AudioCapture>) -> bool;
}

// Corresponds to aimdk_msgs__msg__AudioCapture
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 必要项，时间戳

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AudioCapture {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamps: builtin_interfaces::msg::rmw::Time,

    /// 必要项，麦克风通道数
    pub mic_channels: u8,

    /// 必要项，回采信号通道数
    pub ref_channels: u8,

    /// 必要项，音频格式
    pub info: super::super::msg::rmw::AudioInfo,

    /// 必要项，音频数据
    pub data: super::super::msg::rmw::AudioData,

    /// 可选项，标识发送方来源
    pub pkg_name: rosidl_runtime_rs::String,

}



impl Default for AudioCapture {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__AudioCapture__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__AudioCapture__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for AudioCapture {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioCapture__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioCapture__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioCapture__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for AudioCapture {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for AudioCapture where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/AudioCapture";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AudioCapture() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AudioData() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__AudioData__init(msg: *mut AudioData) -> bool;
    fn aimdk_msgs__msg__AudioData__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<AudioData>, size: usize) -> bool;
    fn aimdk_msgs__msg__AudioData__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<AudioData>);
    fn aimdk_msgs__msg__AudioData__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<AudioData>, out_seq: *mut rosidl_runtime_rs::Sequence<AudioData>) -> bool;
}

// Corresponds to aimdk_msgs__msg__AudioData
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 音频数据

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AudioData {

    // This member is not documented.
    #[allow(missing_docs)]
    pub data: rosidl_runtime_rs::Sequence<u8>,

}



impl Default for AudioData {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__AudioData__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__AudioData__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for AudioData {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioData__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioData__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioData__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for AudioData {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for AudioData where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/AudioData";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AudioData() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AudioFile() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__AudioFile__init(msg: *mut AudioFile) -> bool;
    fn aimdk_msgs__msg__AudioFile__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<AudioFile>, size: usize) -> bool;
    fn aimdk_msgs__msg__AudioFile__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<AudioFile>);
    fn aimdk_msgs__msg__AudioFile__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<AudioFile>, out_seq: *mut rosidl_runtime_rs::Sequence<AudioFile>) -> bool;
}

// Corresponds to aimdk_msgs__msg__AudioFile
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 必要项，标识调用方来源

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AudioFile {

    // This member is not documented.
    #[allow(missing_docs)]
    pub pkg_name: rosidl_runtime_rs::String,

    /// 必要项，文件名
    pub file_name: rosidl_runtime_rs::String,

    /// 必要项，不设置时使用系统默认路径
    pub file_path: rosidl_runtime_rs::String,

    /// pcm格式必要项，wav格式可选项，音频格式
    pub info: super::super::msg::rmw::AudioInfo,

    /// 必要项，优先级(1~10, 默认6)
    pub priority: u32,

    /// 可选项，(1~100) priority + priority_weight% is final priority
    pub priority_weight: u32,

}



impl Default for AudioFile {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__AudioFile__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__AudioFile__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for AudioFile {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioFile__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioFile__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioFile__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for AudioFile {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for AudioFile where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/AudioFile";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AudioFile() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AudioInfo() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__AudioInfo__init(msg: *mut AudioInfo) -> bool;
    fn aimdk_msgs__msg__AudioInfo__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<AudioInfo>, size: usize) -> bool;
    fn aimdk_msgs__msg__AudioInfo__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<AudioInfo>);
    fn aimdk_msgs__msg__AudioInfo__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<AudioInfo>, out_seq: *mut rosidl_runtime_rs::Sequence<AudioInfo>) -> bool;
}

// Corresponds to aimdk_msgs__msg__AudioInfo
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 必要项，通道数

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AudioInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub channels: u8,

    /// 必要项，采样率
    pub sample_rate: u32,

    /// 可选项，写入size
    pub size: u32,

    /// 可选项，Audio format (e.g. S16LE， S32_LE) 默认S16_LE
    pub sample_format: rosidl_runtime_rs::String,

    /// 可选项，Audio coding format (e.g. pcm, wave, opus)
    pub coding_format: rosidl_runtime_rs::String,

}



impl Default for AudioInfo {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__AudioInfo__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__AudioInfo__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for AudioInfo {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioInfo__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioInfo__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioInfo__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for AudioInfo {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for AudioInfo where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/AudioInfo";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AudioInfo() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AudioPlayback() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__AudioPlayback__init(msg: *mut AudioPlayback) -> bool;
    fn aimdk_msgs__msg__AudioPlayback__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<AudioPlayback>, size: usize) -> bool;
    fn aimdk_msgs__msg__AudioPlayback__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<AudioPlayback>);
    fn aimdk_msgs__msg__AudioPlayback__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<AudioPlayback>, out_seq: *mut rosidl_runtime_rs::Sequence<AudioPlayback>) -> bool;
}

// Corresponds to aimdk_msgs__msg__AudioPlayback
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 必要项，时间戳

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AudioPlayback {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamps: builtin_interfaces::msg::rmw::Time,

    /// 必要项，音频格式
    pub info: super::super::msg::rmw::AudioInfo,

    /// 必要项，音频数据
    pub data: super::super::msg::rmw::AudioData,

    /// 必要项，标识发送方来源
    pub pkg_name: rosidl_runtime_rs::String,

    /// 可选项，token_id有变化时会清理播放缓存（用于打断当前播放）
    pub token_id: rosidl_runtime_rs::String,

}



impl Default for AudioPlayback {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__AudioPlayback__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__AudioPlayback__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for AudioPlayback {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioPlayback__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioPlayback__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioPlayback__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for AudioPlayback {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for AudioPlayback where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/AudioPlayback";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AudioPlayback() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__FocusRequester() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__FocusRequester__init(msg: *mut FocusRequester) -> bool;
    fn aimdk_msgs__msg__FocusRequester__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<FocusRequester>, size: usize) -> bool;
    fn aimdk_msgs__msg__FocusRequester__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<FocusRequester>);
    fn aimdk_msgs__msg__FocusRequester__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<FocusRequester>, out_seq: *mut rosidl_runtime_rs::Sequence<FocusRequester>) -> bool;
}

// Corresponds to aimdk_msgs__msg__FocusRequester
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 必要项，标识调用方来源

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct FocusRequester {

    // This member is not documented.
    #[allow(missing_docs)]
    pub pkg_name: rosidl_runtime_rs::String,

    /// 必要项，优先级(1~10, 默认6)
    pub priority: u32,

    /// 可选项，(1~100) priority + priority_weight% is final priority
    pub priority_weight: u32,

}



impl Default for FocusRequester {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__FocusRequester__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__FocusRequester__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for FocusRequester {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__FocusRequester__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__FocusRequester__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__FocusRequester__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for FocusRequester {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for FocusRequester where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/FocusRequester";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__FocusRequester() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__FocusResponse() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__FocusResponse__init(msg: *mut FocusResponse) -> bool;
    fn aimdk_msgs__msg__FocusResponse__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<FocusResponse>, size: usize) -> bool;
    fn aimdk_msgs__msg__FocusResponse__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<FocusResponse>);
    fn aimdk_msgs__msg__FocusResponse__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<FocusResponse>, out_seq: *mut rosidl_runtime_rs::Sequence<FocusResponse>) -> bool;
}

// Corresponds to aimdk_msgs__msg__FocusResponse
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 必要项，标识调用方来源

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct FocusResponse {

    // This member is not documented.
    #[allow(missing_docs)]
    pub pkg_name: rosidl_runtime_rs::String,

    /// 必要项，焦点结果
    /// true: 获取到焦点
    /// false: 丢失焦点
    pub focus_gain: bool,

}



impl Default for FocusResponse {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__FocusResponse__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__FocusResponse__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for FocusResponse {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__FocusResponse__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__FocusResponse__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__FocusResponse__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for FocusResponse {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for FocusResponse where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/FocusResponse";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__FocusResponse() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PlayStateChange() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__PlayStateChange__init(msg: *mut PlayStateChange) -> bool;
    fn aimdk_msgs__msg__PlayStateChange__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayStateChange>, size: usize) -> bool;
    fn aimdk_msgs__msg__PlayStateChange__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayStateChange>);
    fn aimdk_msgs__msg__PlayStateChange__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayStateChange>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayStateChange>) -> bool;
}

// Corresponds to aimdk_msgs__msg__PlayStateChange
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 播放来源

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayStateChange {

    // This member is not documented.
    #[allow(missing_docs)]
    pub pkg_name: rosidl_runtime_rs::String,

    /// 播放状态
    pub state: super::super::msg::rmw::PlayStateType,

}



impl Default for PlayStateChange {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__PlayStateChange__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__PlayStateChange__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayStateChange {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PlayStateChange__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PlayStateChange__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PlayStateChange__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayStateChange {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayStateChange where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/PlayStateChange";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PlayStateChange() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PlayStateType() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__PlayStateType__init(msg: *mut PlayStateType) -> bool;
    fn aimdk_msgs__msg__PlayStateType__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayStateType>, size: usize) -> bool;
    fn aimdk_msgs__msg__PlayStateType__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayStateType>);
    fn aimdk_msgs__msg__PlayStateType__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayStateType>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayStateType>) -> bool;
}

// Corresponds to aimdk_msgs__msg__PlayStateType
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayStateType {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: u8,

}

impl PlayStateType {
    /// 默认关闭状态
    pub const PLAYER_STATE_CLOSED: u8 = 0;

    /// 播放中
    pub const PLAYER_STATE_PLAYING: u8 = 1;

    /// 播放结束
    pub const PLAYER_STATE_STOPED: u8 = 2;

}


impl Default for PlayStateType {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__PlayStateType__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__PlayStateType__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayStateType {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PlayStateType__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PlayStateType__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PlayStateType__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayStateType {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayStateType where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/PlayStateType";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PlayStateType() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__DomainErrorState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__DomainErrorState__init(msg: *mut DomainErrorState) -> bool;
    fn aimdk_msgs__msg__DomainErrorState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<DomainErrorState>, size: usize) -> bool;
    fn aimdk_msgs__msg__DomainErrorState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<DomainErrorState>);
    fn aimdk_msgs__msg__DomainErrorState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<DomainErrorState>, out_seq: *mut rosidl_runtime_rs::Sequence<DomainErrorState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__DomainErrorState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DomainErrorState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: u8,

}

impl DomainErrorState {
    /// 0: 无状态, 1: 阻尼模式, 2: 下电模式, 3: 下使能模式, 4: CAN通信断连模式, 其他：等同于无状态
    /// 无状态
    pub const NONE: u8 = 0;

    /// 阻尼模式
    pub const DAMPING: u8 = 1;

    /// 下电模式
    pub const POWERDOWN: u8 = 2;

    /// 下使能模式
    pub const DISABLE: u8 = 3;

    /// 通信断连模式
    pub const DISCONNECT: u8 = 4;

}


impl Default for DomainErrorState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__DomainErrorState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__DomainErrorState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for DomainErrorState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__DomainErrorState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__DomainErrorState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__DomainErrorState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for DomainErrorState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for DomainErrorState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/DomainErrorState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__DomainErrorState() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HandCommand() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__HandCommand__init(msg: *mut HandCommand) -> bool;
    fn aimdk_msgs__msg__HandCommand__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<HandCommand>, size: usize) -> bool;
    fn aimdk_msgs__msg__HandCommand__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<HandCommand>);
    fn aimdk_msgs__msg__HandCommand__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<HandCommand>, out_seq: *mut rosidl_runtime_rs::Sequence<HandCommand>) -> bool;
}

// Corresponds to aimdk_msgs__msg__HandCommand
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct HandCommand {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub position: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub velocity: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub acceleration: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub deceleration: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub effort: f64,

}



impl Default for HandCommand {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__HandCommand__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__HandCommand__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for HandCommand {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandCommand__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandCommand__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandCommand__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for HandCommand {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for HandCommand where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/HandCommand";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HandCommand() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HandCommandArray() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__HandCommandArray__init(msg: *mut HandCommandArray) -> bool;
    fn aimdk_msgs__msg__HandCommandArray__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<HandCommandArray>, size: usize) -> bool;
    fn aimdk_msgs__msg__HandCommandArray__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<HandCommandArray>);
    fn aimdk_msgs__msg__HandCommandArray__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<HandCommandArray>, out_seq: *mut rosidl_runtime_rs::Sequence<HandCommandArray>) -> bool;
}

// Corresponds to aimdk_msgs__msg__HandCommandArray
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct HandCommandArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub left_hand_type: super::super::msg::rmw::HandType,


    // This member is not documented.
    #[allow(missing_docs)]
    pub left_hands: rosidl_runtime_rs::Sequence<super::super::msg::rmw::HandCommand>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right_hand_type: super::super::msg::rmw::HandType,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right_hands: rosidl_runtime_rs::Sequence<super::super::msg::rmw::HandCommand>,

}



impl Default for HandCommandArray {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__HandCommandArray__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__HandCommandArray__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for HandCommandArray {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandCommandArray__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandCommandArray__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandCommandArray__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for HandCommandArray {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for HandCommandArray where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/HandCommandArray";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HandCommandArray() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HandState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__HandState__init(msg: *mut HandState) -> bool;
    fn aimdk_msgs__msg__HandState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<HandState>, size: usize) -> bool;
    fn aimdk_msgs__msg__HandState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<HandState>);
    fn aimdk_msgs__msg__HandState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<HandState>, out_seq: *mut rosidl_runtime_rs::Sequence<HandState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__HandState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct HandState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub position: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub velocity: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub effort: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub state: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub faultcode: i32,

}



impl Default for HandState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__HandState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__HandState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for HandState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for HandState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for HandState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/HandState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HandState() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HandStateArray() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__HandStateArray__init(msg: *mut HandStateArray) -> bool;
    fn aimdk_msgs__msg__HandStateArray__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<HandStateArray>, size: usize) -> bool;
    fn aimdk_msgs__msg__HandStateArray__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<HandStateArray>);
    fn aimdk_msgs__msg__HandStateArray__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<HandStateArray>, out_seq: *mut rosidl_runtime_rs::Sequence<HandStateArray>) -> bool;
}

// Corresponds to aimdk_msgs__msg__HandStateArray
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct HandStateArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub left_hand_type: super::super::msg::rmw::HandType,


    // This member is not documented.
    #[allow(missing_docs)]
    pub left_hands: rosidl_runtime_rs::Sequence<super::super::msg::rmw::HandState>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub left_touch_sensors: super::super::msg::rmw::HandTouchSensorData,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right_hand_type: super::super::msg::rmw::HandType,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right_hands: rosidl_runtime_rs::Sequence<super::super::msg::rmw::HandState>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right_touch_sensors: super::super::msg::rmw::HandTouchSensorData,

}



impl Default for HandStateArray {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__HandStateArray__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__HandStateArray__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for HandStateArray {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandStateArray__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandStateArray__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandStateArray__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for HandStateArray {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for HandStateArray where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/HandStateArray";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HandStateArray() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HandTouchSensorData() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__HandTouchSensorData__init(msg: *mut HandTouchSensorData) -> bool;
    fn aimdk_msgs__msg__HandTouchSensorData__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<HandTouchSensorData>, size: usize) -> bool;
    fn aimdk_msgs__msg__HandTouchSensorData__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<HandTouchSensorData>);
    fn aimdk_msgs__msg__HandTouchSensorData__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<HandTouchSensorData>, out_seq: *mut rosidl_runtime_rs::Sequence<HandTouchSensorData>) -> bool;
}

// Corresponds to aimdk_msgs__msg__HandTouchSensorData
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 手心手背的触摸传感器数据 5*5, 数组长度一般是25, 雷赛是36，但是雷赛没有手背

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct HandTouchSensorData {

    // This member is not documented.
    #[allow(missing_docs)]
    #[cfg_attr(feature = "serde", serde(with = "serde_big_array::BigArray"))]
    pub palm_touch_data: [u8; 36],


    // This member is not documented.
    #[allow(missing_docs)]
    #[cfg_attr(feature = "serde", serde(with = "serde_big_array::BigArray"))]
    pub back_of_hand_touch_data: [u8; 36],

    /// 指尖触摸传感器数据 4*4, 数组长度一般是16, Omnihands 长度是16，雷赛是12
    pub thumb_touch_data: [u8; 16],


    // This member is not documented.
    #[allow(missing_docs)]
    pub index_finger_touch_data: [u8; 16],


    // This member is not documented.
    #[allow(missing_docs)]
    pub middle_finger_touch_data: [u8; 16],


    // This member is not documented.
    #[allow(missing_docs)]
    pub ring_finger_touch_data: [u8; 16],


    // This member is not documented.
    #[allow(missing_docs)]
    pub little_finger_touch_data: [u8; 16],

}



impl Default for HandTouchSensorData {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__HandTouchSensorData__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__HandTouchSensorData__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for HandTouchSensorData {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandTouchSensorData__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandTouchSensorData__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandTouchSensorData__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for HandTouchSensorData {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for HandTouchSensorData where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/HandTouchSensorData";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HandTouchSensorData() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HandType() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__HandType__init(msg: *mut HandType) -> bool;
    fn aimdk_msgs__msg__HandType__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<HandType>, size: usize) -> bool;
    fn aimdk_msgs__msg__HandType__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<HandType>);
    fn aimdk_msgs__msg__HandType__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<HandType>, out_seq: *mut rosidl_runtime_rs::Sequence<HandType>) -> bool;
}

// Corresponds to aimdk_msgs__msg__HandType
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct HandType {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: u8,

}

impl HandType {
    /// 0: 无状态, 1: 自研灵巧手模式, 2: 爪模式, 3: 雷赛灵巧手, 4: Lite S 灵巧手, 255: 错误
    /// 无状态
    pub const NONE: u8 = 0;

    /// 灵巧手模式
    pub const NIMBLE_HANDS: u8 = 1;

    /// 假爪模式
    pub const CLAW: u8 = 2;

    /// 灵巧手模式
    pub const LEISAI_NIMBLE_HANDS: u8 = 3;

    /// Lite S 灵巧手模式
    pub const LITE_S_HANDS: u8 = 4;

    /// 错误
    pub const ERROR: u8 = 255;

}


impl Default for HandType {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__HandType__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__HandType__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for HandType {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandType__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandType__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HandType__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for HandType {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for HandType where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/HandType";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HandType() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__JointCommand() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__JointCommand__init(msg: *mut JointCommand) -> bool;
    fn aimdk_msgs__msg__JointCommand__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<JointCommand>, size: usize) -> bool;
    fn aimdk_msgs__msg__JointCommand__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<JointCommand>);
    fn aimdk_msgs__msg__JointCommand__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<JointCommand>, out_seq: *mut rosidl_runtime_rs::Sequence<JointCommand>) -> bool;
}

// Corresponds to aimdk_msgs__msg__JointCommand
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointCommand {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub position: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub velocity: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub effort: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stiffness: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub damping: f64,

}



impl Default for JointCommand {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__JointCommand__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__JointCommand__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for JointCommand {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointCommand__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointCommand__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointCommand__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for JointCommand {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for JointCommand where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/JointCommand";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__JointCommand() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__JointCommandArray() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__JointCommandArray__init(msg: *mut JointCommandArray) -> bool;
    fn aimdk_msgs__msg__JointCommandArray__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<JointCommandArray>, size: usize) -> bool;
    fn aimdk_msgs__msg__JointCommandArray__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<JointCommandArray>);
    fn aimdk_msgs__msg__JointCommandArray__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<JointCommandArray>, out_seq: *mut rosidl_runtime_rs::Sequence<JointCommandArray>) -> bool;
}

// Corresponds to aimdk_msgs__msg__JointCommandArray
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointCommandArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub joints: rosidl_runtime_rs::Sequence<super::super::msg::rmw::JointCommand>,

}



impl Default for JointCommandArray {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__JointCommandArray__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__JointCommandArray__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for JointCommandArray {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointCommandArray__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointCommandArray__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointCommandArray__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for JointCommandArray {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for JointCommandArray where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/JointCommandArray";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__JointCommandArray() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__JointState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__JointState__init(msg: *mut JointState) -> bool;
    fn aimdk_msgs__msg__JointState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<JointState>, size: usize) -> bool;
    fn aimdk_msgs__msg__JointState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<JointState>);
    fn aimdk_msgs__msg__JointState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<JointState>, out_seq: *mut rosidl_runtime_rs::Sequence<JointState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__JointState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub position: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub velocity: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub effort: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub error_code: u16,

}



impl Default for JointState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__JointState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__JointState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for JointState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for JointState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for JointState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/JointState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__JointState() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__JointStateArray() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__JointStateArray__init(msg: *mut JointStateArray) -> bool;
    fn aimdk_msgs__msg__JointStateArray__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<JointStateArray>, size: usize) -> bool;
    fn aimdk_msgs__msg__JointStateArray__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<JointStateArray>);
    fn aimdk_msgs__msg__JointStateArray__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<JointStateArray>, out_seq: *mut rosidl_runtime_rs::Sequence<JointStateArray>) -> bool;
}

// Corresponds to aimdk_msgs__msg__JointStateArray
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointStateArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub state: super::super::msg::rmw::DomainErrorState,


    // This member is not documented.
    #[allow(missing_docs)]
    pub joints: rosidl_runtime_rs::Sequence<super::super::msg::rmw::JointState>,

}



impl Default for JointStateArray {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__JointStateArray__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__JointStateArray__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for JointStateArray {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointStateArray__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointStateArray__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__JointStateArray__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for JointStateArray {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for JointStateArray where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/JointStateArray";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__JointStateArray() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PmuLedState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__PmuLedState__init(msg: *mut PmuLedState) -> bool;
    fn aimdk_msgs__msg__PmuLedState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PmuLedState>, size: usize) -> bool;
    fn aimdk_msgs__msg__PmuLedState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PmuLedState>);
    fn aimdk_msgs__msg__PmuLedState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PmuLedState>, out_seq: *mut rosidl_runtime_rs::Sequence<PmuLedState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__PmuLedState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// PMU LedStrip 状态

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PmuLedState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,

    /// 来源追踪
    pub trace_id: rosidl_runtime_rs::String,

    /// 灯带模式
    pub led_strip_mode: u8,

    /// 红色分量
    pub r: u8,

    /// 绿色分量
    pub g: u8,

    /// 蓝色分量
    pub b: u8,

    /// 优先级
    pub priority: i32,

}

impl PmuLedState {
    /// led_strip_mode: 灯带模式枚举
    /// 常亮
    pub const LED_STRIP_MODE_CONSTANT: u8 = 0;

    /// 呼吸，4s周期，亮度正弦变化
    pub const LED_STRIP_MODE_BREATH: u8 = 1;

    /// 闪烁，1s周期，0.5s亮，0.5s灭
    pub const LED_STRIP_MODE_FLASH: u8 = 2;

    /// 流水，2s周期，从左到右依次点亮，然后灭
    pub const LED_STRIP_MODE_FLOW: u8 = 3;

    /// 无效
    pub const LED_STRIP_MODE_MAX: u8 = 4;

}


impl Default for PmuLedState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__PmuLedState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__PmuLedState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PmuLedState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PmuLedState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PmuLedState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PmuLedState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PmuLedState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PmuLedState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/PmuLedState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PmuLedState() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PmuState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__PmuState__init(msg: *mut PmuState) -> bool;
    fn aimdk_msgs__msg__PmuState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PmuState>, size: usize) -> bool;
    fn aimdk_msgs__msg__PmuState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PmuState>);
    fn aimdk_msgs__msg__PmuState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PmuState>, out_seq: *mut rosidl_runtime_rs::Sequence<PmuState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__PmuState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// -------------- pmu -------------- #
/// 版本信息

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PmuState {
    /// 软件版本
    pub pmu_software_version: rosidl_runtime_rs::String,

    /// 硬件版本
    pub pmu_hardware_version: rosidl_runtime_rs::String,

    /// 协议版本
    pub pmu_protocol_version: rosidl_runtime_rs::String,

    /// 布尔状态
    pub pmu_bool_status: u32,

    /// 布尔状态位定义说明：
    /// bit 0: rk3588PowerGood          RK3588 电源状态
    /// bit 1: rk3588Monitor1           RK3588 监控状态1
    /// bit 2: rk3588Monitor2           RK3588 监控状态2
    /// bit 3: orinPowerGood            ORIN 电源状态
    /// bit 4: orinMonitor1             ORIN 监控状态1
    /// bit 5: orinMonitor2             ORIN 监控状态2
    /// bit 6: bus48vOverCurrent        48V 总线过流
    /// bit 7: bus48vOverTemperature    48V 总线过温
    /// bit 8: rk3588PlugDetect         RK3588 插入检测
    /// bit 9: orinNXPlugDetect         ORIN NX 插入检测
    /// bits 10~31: reserved            保留位
    /// 电流信息
    /// 头部电流（单位：A）
    pub head_power_current: f64,

    /// 48V输出电流（单位：A）
    pub output_48v_current: f64,

    /// rk3588电流（单位：A）
    pub rk3588_current: f64,

    /// 12V输出电流（单位：A）
    pub output_12v_current: f64,

    /// 48V总线电流（单位：A）
    pub bus_48v_current: f64,

    /// ORIN电流（单位：A）
    pub orin_current: f64,

    /// 电压信息
    /// 48V PMOS电压（单位：V）
    pub bus_48v_pmos_voltage: f64,

    /// 电池电压（单位：V）
    pub battery_voltage: f64,

    /// 风扇电压（单位：V）
    pub fan_voltage: f64,

    /// 12V输出电压（单位：V）
    pub output_12v_voltage: f64,

    /// 48V输出电压（单位：V）
    pub output_48v_voltage: f64,

    /// 48V总线电压（单位：V）
    pub bus_48v_voltage: f64,

    /// 头部电压（单位：V）
    pub head_power_voltage: f64,

    /// ORIN电压（单位：V）
    pub orin_voltage: f64,

    /// rk3588电压（单位：V）
    pub rk3588_voltage: f64,

    /// 其他狀态
    /// 风扇转速（单位：RPM）
    pub fan_speed: f64,

    /// 风扇转速百分比（单位：%）
    pub fan_pecentage: u8,

    /// 温度（单位: °C）
    pub pmu_temperature: f64,

    /// -------------- bms -------------- #
    /// 版本信息
    /// 厂家信息
    pub bms_manufacturer: rosidl_runtime_rs::String,

    /// 序列号
    pub bms_serial_number: rosidl_runtime_rs::String,

    /// 硬件版本
    pub bms_hardware_version: rosidl_runtime_rs::String,

    /// 软件版本
    pub bms_software_version: rosidl_runtime_rs::String,

    /// 状态信息
    /// 状态位和状态码
    pub bms_status_bits: u32,

    /// 状态位和状态码说明
    /// bit 0: chargeFlag                           充电标志
    /// bit 1: chargeOverCurrentFlag                充电过流标志
    /// bit 2: dischargeFlag                        放电标志
    /// bit 3: dischargeOverCurrentFlag             放电过流标志
    /// bit 4: shortCircuitFlag                     电池短路标志
    /// bit 5: cellOverVoltageFlag                  电芯电压过压标志
    /// bit 6: cellUnderVoltageFlag                 电芯电压欠压标志
    /// bit 7: batteryOverVoltageFlag               电池总电压过压标志
    /// bit 8 batteryUnderVoltageFlag               电池总电压欠压标志
    /// bit 9: cellOpenCircuitFlag                  电芯检测到开路标志
    /// bit 10: ntcOpenCircuitFlag                  温度传感器检测到开路标志
    /// bit 11: cellDischargeOverTemperatureFlag    电芯温度超过放电温度上限标志
    /// bit 12: cellChargeOverTemperatureFlag       电芯温度超过充电温度上限标志
    /// bit 13: cellDischargeUnderTemperatureFlag   电芯温度低于放电温度下限标志
    /// bit 14: cellChargeUnderTemperatureFlag      电芯温度低于充电温度下限标志
    /// bit 15: reserved_1                          保留位
    /// bit 16: cellMaxVoltageDiffOverHighFlag      电芯最大电压差超过上限标志
    /// bit 17: mosfetChargeDisableFlag             MOSFET禁止充电标志
    /// bit 18: mosfetDischargeDisableFlag          MOSFET禁止放电标志
    /// bit 19: mosfetOverTemperatureFlag           MOSFET温度超过工作温度上限标志
    /// bit 20: balanceLineResistanceOverHighFlag   电池包均衡线电阻超过上限标志
    /// bit 21~31: reserved_11                      保留位
    /// 电池包均衡线电阻（单位：mΩ）
    pub battery_balance_line_resistance: u16,

    /// 电池包电压（单位：V）
    pub battery_pack_voltage: f64,

    /// 电池包电流（单位：A，充电为正，放电为负）
    pub battery_current: f64,

    /// 电池包输出功率（单位：W）
    pub battery_output_power: f64,

    /// 电池包当前温度（单位：℃）
    pub battery_temperature: f64,

    /// 当前电池剩余容量（单位：mAh）
    pub battery_remaining_capacity: u32,

    /// 当前电池剩余容量百分比（单位：％）
    pub battery_remaining_capacity_percentage: u8,

    /// 当前电池包完整循环次数（单位：次）
    pub battery_cycle_count: u16,

    /// 总充放电容量累计（单位：Ah）
    pub battery_cycle_total_capacity: u32,

}



impl Default for PmuState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__PmuState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__PmuState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PmuState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PmuState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PmuState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PmuState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PmuState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PmuState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/PmuState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PmuState() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__TouchState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__TouchState__init(msg: *mut TouchState) -> bool;
    fn aimdk_msgs__msg__TouchState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<TouchState>, size: usize) -> bool;
    fn aimdk_msgs__msg__TouchState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<TouchState>);
    fn aimdk_msgs__msg__TouchState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<TouchState>, out_seq: *mut rosidl_runtime_rs::Sequence<TouchState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__TouchState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// --------------------------------------------------------------------------------------------------------------
/// 机器人触摸传感器状态
/// --------------------------------------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct TouchState {
    /// 触摸传感器状态消息
    pub header: super::super::msg::rmw::MessageHeader,

    /// 触摸事件类型
    pub event_type: u8,

    /// 8个通道的原始传感器数值
    pub data: [u32; 8],

    /// 8个通道对应的触摸阈值
    pub threshold: [u32; 8],

    /// 8个通道的触摸状态（true表示触摸）
    pub is_touched: [bool; 8],

}

impl TouchState {
    /// 触摸事件类型常量定义
    /// 未知
    pub const UNKNOWN: u8 = 0;

    /// 空闲
    pub const IDLE: u8 = 1;

    /// 触摸
    pub const TOUCH: u8 = 2;

    /// 滑动
    pub const SLIDE: u8 = 3;

    /// 单击
    pub const PAT_ONCE: u8 = 4;

    /// 双击
    pub const PAT_TWICE: u8 = 5;

    /// 三击
    pub const PAT_TRIPLE: u8 = 6;

}


impl Default for TouchState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__TouchState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__TouchState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for TouchState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__TouchState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__TouchState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__TouchState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for TouchState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for TouchState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/TouchState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__TouchState() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AlertCode() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__AlertCode__init(msg: *mut AlertCode) -> bool;
    fn aimdk_msgs__msg__AlertCode__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<AlertCode>, size: usize) -> bool;
    fn aimdk_msgs__msg__AlertCode__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<AlertCode>);
    fn aimdk_msgs__msg__AlertCode__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<AlertCode>, out_seq: *mut rosidl_runtime_rs::Sequence<AlertCode>) -> bool;
}

// Corresponds to aimdk_msgs__msg__AlertCode
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// ns 时间辍,单位为纳秒

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AlertCode {

    // This member is not documented.
    #[allow(missing_docs)]
    pub timestamp: u64,

    /// 告警第一次发生的时间戳，单位为纳秒
    pub first_timestamp: u64,

    /// 告警码，字符串形式
    pub code: rosidl_runtime_rs::String,

}



impl Default for AlertCode {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__AlertCode__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__AlertCode__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for AlertCode {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AlertCode__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AlertCode__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AlertCode__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for AlertCode {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for AlertCode where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/AlertCode";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AlertCode() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AlertCodeArray() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__AlertCodeArray__init(msg: *mut AlertCodeArray) -> bool;
    fn aimdk_msgs__msg__AlertCodeArray__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<AlertCodeArray>, size: usize) -> bool;
    fn aimdk_msgs__msg__AlertCodeArray__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<AlertCodeArray>);
    fn aimdk_msgs__msg__AlertCodeArray__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<AlertCodeArray>, out_seq: *mut rosidl_runtime_rs::Sequence<AlertCodeArray>) -> bool;
}

// Corresponds to aimdk_msgs__msg__AlertCodeArray
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 消息头

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AlertCodeArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub list: rosidl_runtime_rs::Sequence<super::super::msg::rmw::AlertCode>,

}



impl Default for AlertCodeArray {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__AlertCodeArray__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__AlertCodeArray__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for AlertCodeArray {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AlertCodeArray__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AlertCodeArray__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AlertCodeArray__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for AlertCodeArray {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for AlertCodeArray where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/AlertCodeArray";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AlertCodeArray() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__DiagnosticInfo() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__DiagnosticInfo__init(msg: *mut DiagnosticInfo) -> bool;
    fn aimdk_msgs__msg__DiagnosticInfo__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<DiagnosticInfo>, size: usize) -> bool;
    fn aimdk_msgs__msg__DiagnosticInfo__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<DiagnosticInfo>);
    fn aimdk_msgs__msg__DiagnosticInfo__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<DiagnosticInfo>, out_seq: *mut rosidl_runtime_rs::Sequence<DiagnosticInfo>) -> bool;
}

// Corresponds to aimdk_msgs__msg__DiagnosticInfo
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// ns 时间辍

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DiagnosticInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub timestamp: u64,

    /// 诊断第一次发生的时间戳，单位为纳秒
    pub first_timestamp: u64,

    /// 异常类型
    pub type_: super::super::msg::rmw::DiagnosticType,

    /// 模块ID
    pub module_id: u8,

    /// 模块诊断码
    pub code: u32,

    /// 模块诊断码
    pub diag_code: u64,

    /// 模块诊断信息
    pub info: rosidl_runtime_rs::String,

}



impl Default for DiagnosticInfo {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__DiagnosticInfo__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__DiagnosticInfo__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for DiagnosticInfo {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__DiagnosticInfo__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__DiagnosticInfo__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__DiagnosticInfo__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for DiagnosticInfo {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for DiagnosticInfo where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/DiagnosticInfo";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__DiagnosticInfo() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__DiagnosticInfoArray() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__DiagnosticInfoArray__init(msg: *mut DiagnosticInfoArray) -> bool;
    fn aimdk_msgs__msg__DiagnosticInfoArray__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<DiagnosticInfoArray>, size: usize) -> bool;
    fn aimdk_msgs__msg__DiagnosticInfoArray__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<DiagnosticInfoArray>);
    fn aimdk_msgs__msg__DiagnosticInfoArray__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<DiagnosticInfoArray>, out_seq: *mut rosidl_runtime_rs::Sequence<DiagnosticInfoArray>) -> bool;
}

// Corresponds to aimdk_msgs__msg__DiagnosticInfoArray
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 消息头

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DiagnosticInfoArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub diagnostics: rosidl_runtime_rs::Sequence<super::super::msg::rmw::DiagnosticInfo>,

}



impl Default for DiagnosticInfoArray {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__DiagnosticInfoArray__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__DiagnosticInfoArray__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for DiagnosticInfoArray {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__DiagnosticInfoArray__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__DiagnosticInfoArray__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__DiagnosticInfoArray__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for DiagnosticInfoArray {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for DiagnosticInfoArray where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/DiagnosticInfoArray";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__DiagnosticInfoArray() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__DiagnosticType() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__DiagnosticType__init(msg: *mut DiagnosticType) -> bool;
    fn aimdk_msgs__msg__DiagnosticType__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<DiagnosticType>, size: usize) -> bool;
    fn aimdk_msgs__msg__DiagnosticType__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<DiagnosticType>);
    fn aimdk_msgs__msg__DiagnosticType__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<DiagnosticType>, out_seq: *mut rosidl_runtime_rs::Sequence<DiagnosticType>) -> bool;
}

// Corresponds to aimdk_msgs__msg__DiagnosticType
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DiagnosticType {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: i32,

}

impl DiagnosticType {
    /// 正常类型 该类型异常需要周期性上报
    pub const NORMAL: i32 = 0;

    /// 触发式异常 设置异常为产生状态
    pub const TRIGGER_APPEAR: i32 = 1;

    /// 触发式异常 设置异常为消失状态
    pub const TRIGGER_DISAPPEAR: i32 = 2;

}


impl Default for DiagnosticType {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__DiagnosticType__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__DiagnosticType__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for DiagnosticType {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__DiagnosticType__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__DiagnosticType__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__DiagnosticType__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for DiagnosticType {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for DiagnosticType where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/DiagnosticType";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__DiagnosticType() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HdsEventQuery() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__HdsEventQuery__init(msg: *mut HdsEventQuery) -> bool;
    fn aimdk_msgs__msg__HdsEventQuery__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<HdsEventQuery>, size: usize) -> bool;
    fn aimdk_msgs__msg__HdsEventQuery__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<HdsEventQuery>);
    fn aimdk_msgs__msg__HdsEventQuery__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<HdsEventQuery>, out_seq: *mut rosidl_runtime_rs::Sequence<HdsEventQuery>) -> bool;
}

// Corresponds to aimdk_msgs__msg__HdsEventQuery
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 起始时间戳，单位为纳秒，0 表示不限制

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct HdsEventQuery {

    // This member is not documented.
    #[allow(missing_docs)]
    pub start_time: u64,

    /// 结束时间戳，单位为纳秒，0 表示不限制
    pub end_time: u64,

    /// 按诊断码过滤
    pub diag_codes: rosidl_runtime_rs::Sequence<u64>,

    /// 按告警码过滤
    pub alert_codes: rosidl_runtime_rs::Sequence<rosidl_runtime_rs::String>,

    /// 按告警部位过滤
    pub alert_locations: rosidl_runtime_rs::Sequence<rosidl_runtime_rs::String>,

    /// 状态过滤
    pub state: u8,

    /// 是否按时间倒序
    pub order_desc: bool,

    /// 分页偏移
    pub offset: u32,

    /// 分页条数
    pub limit: u32,

}

impl HdsEventQuery {

    // This constant is not documented.
    #[allow(missing_docs)]
    pub const STATE_ALL: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const STATE_ACTIVE: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const STATE_RECOVERED: u8 = 2;

}


impl Default for HdsEventQuery {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__HdsEventQuery__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__HdsEventQuery__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for HdsEventQuery {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HdsEventQuery__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HdsEventQuery__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HdsEventQuery__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for HdsEventQuery {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for HdsEventQuery where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/HdsEventQuery";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HdsEventQuery() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HdsEventRecord() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__HdsEventRecord__init(msg: *mut HdsEventRecord) -> bool;
    fn aimdk_msgs__msg__HdsEventRecord__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<HdsEventRecord>, size: usize) -> bool;
    fn aimdk_msgs__msg__HdsEventRecord__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<HdsEventRecord>);
    fn aimdk_msgs__msg__HdsEventRecord__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<HdsEventRecord>, out_seq: *mut rosidl_runtime_rs::Sequence<HdsEventRecord>) -> bool;
}

// Corresponds to aimdk_msgs__msg__HdsEventRecord
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 历史事件记录 ID

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct HdsEventRecord {

    // This member is not documented.
    #[allow(missing_docs)]
    pub id: u64,

    /// 诊断码
    pub diag_code: u64,

    /// 告警码
    pub alert_code: rosidl_runtime_rs::String,

    /// 告警部位，当前预留
    pub alert_location: rosidl_runtime_rs::String,

    /// 首次发生时间戳，单位为纳秒
    pub first_timestamp: u64,

    /// 最近发生时间戳，单位为纳秒
    pub last_timestamp: u64,

    /// 恢复时间戳，单位为纳秒，0 表示未恢复
    pub recover_timestamp: u64,

    /// 持续时长，单位为纳秒
    pub duration_ns: u64,

    /// 是否已恢复
    pub recovered: bool,

}



impl Default for HdsEventRecord {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__HdsEventRecord__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__HdsEventRecord__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for HdsEventRecord {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HdsEventRecord__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HdsEventRecord__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HdsEventRecord__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for HdsEventRecord {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for HdsEventRecord where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/HdsEventRecord";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HdsEventRecord() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PostProcSig() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__PostProcSig__init(msg: *mut PostProcSig) -> bool;
    fn aimdk_msgs__msg__PostProcSig__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PostProcSig>, size: usize) -> bool;
    fn aimdk_msgs__msg__PostProcSig__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PostProcSig>);
    fn aimdk_msgs__msg__PostProcSig__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PostProcSig>, out_seq: *mut rosidl_runtime_rs::Sequence<PostProcSig>) -> bool;
}

// Corresponds to aimdk_msgs__msg__PostProcSig
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// PostProcSig.msg
/// 诊断码和信号集合的组合

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PostProcSig {
    /// 时间戳
    pub timestamp: u64,

    /// 诊断码
    pub diag_code: u64,

    /// 信号集合
    pub sig_set: super::super::msg::rmw::SigSet,

}



impl Default for PostProcSig {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__PostProcSig__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__PostProcSig__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PostProcSig {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PostProcSig__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PostProcSig__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PostProcSig__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PostProcSig {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PostProcSig where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/PostProcSig";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PostProcSig() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PostProcSigArray() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__PostProcSigArray__init(msg: *mut PostProcSigArray) -> bool;
    fn aimdk_msgs__msg__PostProcSigArray__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PostProcSigArray>, size: usize) -> bool;
    fn aimdk_msgs__msg__PostProcSigArray__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PostProcSigArray>);
    fn aimdk_msgs__msg__PostProcSigArray__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PostProcSigArray>, out_seq: *mut rosidl_runtime_rs::Sequence<PostProcSigArray>) -> bool;
}

// Corresponds to aimdk_msgs__msg__PostProcSigArray
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// PostProcSigArray.msg
/// 诊断码和信号集合的数组

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PostProcSigArray {
    /// 消息头
    pub header: super::super::msg::rmw::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub post_proc_sig: rosidl_runtime_rs::Sequence<super::super::msg::rmw::PostProcSig>,

}



impl Default for PostProcSigArray {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__PostProcSigArray__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__PostProcSigArray__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PostProcSigArray {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PostProcSigArray__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PostProcSigArray__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PostProcSigArray__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PostProcSigArray {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PostProcSigArray where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/PostProcSigArray";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PostProcSigArray() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__SigSet() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__SigSet__init(msg: *mut SigSet) -> bool;
    fn aimdk_msgs__msg__SigSet__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SigSet>, size: usize) -> bool;
    fn aimdk_msgs__msg__SigSet__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SigSet>);
    fn aimdk_msgs__msg__SigSet__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SigSet>, out_seq: *mut rosidl_runtime_rs::Sequence<SigSet>) -> bool;
}

// Corresponds to aimdk_msgs__msg__SigSet
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// SigSet.msg
/// 信号集合定义

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SigSet {
    /// 整机行为后处理信号
    pub robot_sig: i32,

    /// 运动行为信号
    pub motion_sig: u8,

    /// 声音行为信号
    pub sound_sig: u8,

    /// 灯行为信号
    pub led_sig: u8,

    /// 表情行为信号
    pub facial_sig: u8,

    /// 预留信号
    pub reserve: u32,

    /// 功能禁用信号
    pub funcdisable_sig: u64,

}



impl Default for SigSet {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__SigSet__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__SigSet__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SigSet {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__SigSet__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__SigSet__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__SigSet__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SigSet {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SigSet where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/SigSet";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__SigSet() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AgentProperties() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__AgentProperties__init(msg: *mut AgentProperties) -> bool;
    fn aimdk_msgs__msg__AgentProperties__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<AgentProperties>, size: usize) -> bool;
    fn aimdk_msgs__msg__AgentProperties__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<AgentProperties>);
    fn aimdk_msgs__msg__AgentProperties__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<AgentProperties>, out_seq: *mut rosidl_runtime_rs::Sequence<AgentProperties>) -> bool;
}

// Corresponds to aimdk_msgs__msg__AgentProperties
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AgentProperties {

    // This member is not documented.
    #[allow(missing_docs)]
    pub properties: rosidl_runtime_rs::Sequence<super::super::msg::rmw::AgentPropertiesValue>,

}



impl Default for AgentProperties {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__AgentProperties__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__AgentProperties__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for AgentProperties {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AgentProperties__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AgentProperties__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AgentProperties__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for AgentProperties {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for AgentProperties where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/AgentProperties";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AgentProperties() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AgentPropertiesValue() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__AgentPropertiesValue__init(msg: *mut AgentPropertiesValue) -> bool;
    fn aimdk_msgs__msg__AgentPropertiesValue__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<AgentPropertiesValue>, size: usize) -> bool;
    fn aimdk_msgs__msg__AgentPropertiesValue__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<AgentPropertiesValue>);
    fn aimdk_msgs__msg__AgentPropertiesValue__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<AgentPropertiesValue>, out_seq: *mut rosidl_runtime_rs::Sequence<AgentPropertiesValue>) -> bool;
}

// Corresponds to aimdk_msgs__msg__AgentPropertiesValue
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AgentPropertiesValue {

    // This member is not documented.
    #[allow(missing_docs)]
    pub key: super::super::msg::rmw::AgentPropertyIdType,


    // This member is not documented.
    #[allow(missing_docs)]
    pub value: rosidl_runtime_rs::String,

}



impl Default for AgentPropertiesValue {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__AgentPropertiesValue__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__AgentPropertiesValue__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for AgentPropertiesValue {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AgentPropertiesValue__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AgentPropertiesValue__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AgentPropertiesValue__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for AgentPropertiesValue {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for AgentPropertiesValue where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/AgentPropertiesValue";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AgentPropertiesValue() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AgentPropertyIdType() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__AgentPropertyIdType__init(msg: *mut AgentPropertyIdType) -> bool;
    fn aimdk_msgs__msg__AgentPropertyIdType__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<AgentPropertyIdType>, size: usize) -> bool;
    fn aimdk_msgs__msg__AgentPropertyIdType__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<AgentPropertyIdType>);
    fn aimdk_msgs__msg__AgentPropertyIdType__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<AgentPropertyIdType>, out_seq: *mut rosidl_runtime_rs::Sequence<AgentPropertyIdType>) -> bool;
}

// Corresponds to aimdk_msgs__msg__AgentPropertyIdType
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AgentPropertyIdType {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: u8,

}

impl AgentPropertyIdType {

    // This constant is not documented.
    #[allow(missing_docs)]
    pub const AGENT_PROPERTY_UNDEFINED: u8 = 0;

    /// value: "zh/en"
    pub const AGENT_PROPERTY_LANGUAGE: u8 = 1;

    /// 运行模式 value: "normal/only_voice/no_voice" normal: 正常模式，启用语音助手和语音识别  only_voice: 只启用提供降噪后音频  no_voice: 完全禁用agent，音频都不进行获取提供
    pub const AGENT_PROPERTY_RUN_MODE: u8 = 2;

    /// value: true/false
    pub const AGENT_PROPERTY_GREET: u8 = 3;

    /// value: true/false
    pub const AGENT_PROPERTY_HEAD_FOLLOW: u8 = 4;

    /// value: "60" 超时时间，单位秒
    pub const AGENT_PROPERTY_DUPLEX_TIMEOUT: u8 = 5;

    /// value: "环境切换指令"
    pub const AGENT_PROPERTY_ENVIRONMENT_SWITCH: u8 = 6;

    /// value: "人脸迎宾"
    pub const AGENT_PROPERTY_WELCOME_STATUS: u8 = 7;

    /// value: "服务站点切换"
    pub const AGENT_PROPERTY_SITE_SWITCH: u8 = 8;

    /// value: "语言支持列表（只读）"
    pub const AGENT_PROPERTY_LANGUAGE_LIST: u8 = 9;

}


impl Default for AgentPropertyIdType {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__AgentPropertyIdType__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__AgentPropertyIdType__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for AgentPropertyIdType {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AgentPropertyIdType__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AgentPropertyIdType__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AgentPropertyIdType__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for AgentPropertyIdType {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for AgentPropertyIdType where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/AgentPropertyIdType";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AgentPropertyIdType() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AudioVadStateType() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__AudioVadStateType__init(msg: *mut AudioVadStateType) -> bool;
    fn aimdk_msgs__msg__AudioVadStateType__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<AudioVadStateType>, size: usize) -> bool;
    fn aimdk_msgs__msg__AudioVadStateType__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<AudioVadStateType>);
    fn aimdk_msgs__msg__AudioVadStateType__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<AudioVadStateType>, out_seq: *mut rosidl_runtime_rs::Sequence<AudioVadStateType>) -> bool;
}

// Corresponds to aimdk_msgs__msg__AudioVadStateType
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AudioVadStateType {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: u8,

}

impl AudioVadStateType {

    // This constant is not documented.
    #[allow(missing_docs)]
    pub const AUDIO_VAD_STATE_NONE: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const AUDIO_VAD_STATE_BEGIN: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const AUDIO_VAD_STATE_PROCESSING: u8 = 2;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const AUDIO_VAD_STATE_END: u8 = 3;

}


impl Default for AudioVadStateType {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__AudioVadStateType__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__AudioVadStateType__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for AudioVadStateType {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioVadStateType__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioVadStateType__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__AudioVadStateType__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for AudioVadStateType {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for AudioVadStateType where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/AudioVadStateType";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__AudioVadStateType() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PlayTtsRequest() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__PlayTtsRequest__init(msg: *mut PlayTtsRequest) -> bool;
    fn aimdk_msgs__msg__PlayTtsRequest__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayTtsRequest>, size: usize) -> bool;
    fn aimdk_msgs__msg__PlayTtsRequest__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayTtsRequest>);
    fn aimdk_msgs__msg__PlayTtsRequest__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayTtsRequest>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayTtsRequest>) -> bool;
}

// Corresponds to aimdk_msgs__msg__PlayTtsRequest
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 必要项

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayTtsRequest {

    // This member is not documented.
    #[allow(missing_docs)]
    pub text: rosidl_runtime_rs::String,

    /// 必要项，默认使用 INTERACTION_L6
    pub priority_level: super::super::msg::rmw::TtsPriorityLevel,

    /// 可选，非产品要求勿用，优先级加权参数(0-99)，最小单位为 1
    pub priority_weight: u32,

    /// 必要项，标识调用方来源
    pub domain: rosidl_runtime_rs::String,

    /// 可选，用于标识播报的请求id
    pub trace_id: rosidl_runtime_rs::String,

    /// 必要项，是否打断同等优先级播报（ true：打断；false：不打断，进入队列播报）
    pub is_interrupted: bool,

}



impl Default for PlayTtsRequest {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__PlayTtsRequest__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__PlayTtsRequest__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayTtsRequest {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PlayTtsRequest__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PlayTtsRequest__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PlayTtsRequest__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayTtsRequest {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayTtsRequest where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/PlayTtsRequest";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PlayTtsRequest() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PlayTtsResponse() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__PlayTtsResponse__init(msg: *mut PlayTtsResponse) -> bool;
    fn aimdk_msgs__msg__PlayTtsResponse__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayTtsResponse>, size: usize) -> bool;
    fn aimdk_msgs__msg__PlayTtsResponse__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayTtsResponse>);
    fn aimdk_msgs__msg__PlayTtsResponse__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayTtsResponse>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayTtsResponse>) -> bool;
}

// Corresponds to aimdk_msgs__msg__PlayTtsResponse
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// PlayMediaFileRequest 同样复用此 rsp，file_name 放在 text 中

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayTtsResponse {

    // This member is not documented.
    #[allow(missing_docs)]
    pub text: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub priority_level: super::super::msg::rmw::TtsPriorityLevel,

    /// 加权参数(0-10)，最小单位为 1
    pub priority_weight: u32,

    /// 标识调用方来源
    pub domain: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub trace_id: rosidl_runtime_rs::String,

    /// 是否成功播放
    pub is_success: bool,

    /// 错误信息
    pub error_message: rosidl_runtime_rs::String,

    /// 当前文本预计耗时（单位：毫秒）
    pub estimated_duration: u32,

    /// 错误码
    pub error_code: u8,

}

impl PlayTtsResponse {
    /// ========== 错误码枚举 ==========
    /// 无错误，对应 is_success = true
    pub const ERROR_NONE: u8 = 0;

    /// 当前正在处理更高优先级的播报，本次请求被让位
    pub const ERROR_HIGHER_PRIORITY_BUSY: u8 = 1;

    /// 网络断开
    pub const ERROR_NETWORK_DISCONNECTED: u8 = 2;

    /// 未知错误
    pub const ERROR_UNKNOWN: u8 = 3;

}


impl Default for PlayTtsResponse {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__PlayTtsResponse__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__PlayTtsResponse__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayTtsResponse {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PlayTtsResponse__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PlayTtsResponse__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PlayTtsResponse__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayTtsResponse {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayTtsResponse where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/PlayTtsResponse";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PlayTtsResponse() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ProcessedAudioOutput() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__ProcessedAudioOutput__init(msg: *mut ProcessedAudioOutput) -> bool;
    fn aimdk_msgs__msg__ProcessedAudioOutput__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ProcessedAudioOutput>, size: usize) -> bool;
    fn aimdk_msgs__msg__ProcessedAudioOutput__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ProcessedAudioOutput>);
    fn aimdk_msgs__msg__ProcessedAudioOutput__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ProcessedAudioOutput>, out_seq: *mut rosidl_runtime_rs::Sequence<ProcessedAudioOutput>) -> bool;
}

// Corresponds to aimdk_msgs__msg__ProcessedAudioOutput
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ProcessedAudioOutput {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stream_id: u32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub audio_vad_state: super::super::msg::rmw::AudioVadStateType,


    // This member is not documented.
    #[allow(missing_docs)]
    pub audio_data: rosidl_runtime_rs::Sequence<u8>,

}



impl Default for ProcessedAudioOutput {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__ProcessedAudioOutput__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__ProcessedAudioOutput__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ProcessedAudioOutput {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ProcessedAudioOutput__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ProcessedAudioOutput__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__ProcessedAudioOutput__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ProcessedAudioOutput {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ProcessedAudioOutput where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/ProcessedAudioOutput";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__ProcessedAudioOutput() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__TtsPriorityLevel() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__TtsPriorityLevel__init(msg: *mut TtsPriorityLevel) -> bool;
    fn aimdk_msgs__msg__TtsPriorityLevel__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<TtsPriorityLevel>, size: usize) -> bool;
    fn aimdk_msgs__msg__TtsPriorityLevel__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<TtsPriorityLevel>);
    fn aimdk_msgs__msg__TtsPriorityLevel__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<TtsPriorityLevel>, out_seq: *mut rosidl_runtime_rs::Sequence<TtsPriorityLevel>) -> bool;
}

// Corresponds to aimdk_msgs__msg__TtsPriorityLevel
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct TtsPriorityLevel {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: u8,

}

impl TtsPriorityLevel {

    // This constant is not documented.
    #[allow(missing_docs)]
    pub const UNKNOWN: u8 = 0;

    /// 后台服务层
    pub const BACKGROUND_L1: u8 = 1;

    /// 主动服务层
    pub const SERVICE_L2: u8 = 2;

    /// 任务执行层
    pub const MISSION_L4: u8 = 4;

    /// 交互相应层
    pub const INTERACTION_L6: u8 = 6;

    /// 系统提示层
    /// 危险预警层
    pub const SYSTEM_L7: u8 = 7;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const WARNING_L8: u8 = 8;

    /// 生命安全层
    pub const SAFETY_L10: u8 = 10;

}


impl Default for TtsPriorityLevel {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__TtsPriorityLevel__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__TtsPriorityLevel__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for TtsPriorityLevel {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__TtsPriorityLevel__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__TtsPriorityLevel__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__TtsPriorityLevel__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for TtsPriorityLevel {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for TtsPriorityLevel where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/TtsPriorityLevel";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__TtsPriorityLevel() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McAction() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McAction__init(msg: *mut McAction) -> bool;
    fn aimdk_msgs__msg__McAction__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McAction>, size: usize) -> bool;
    fn aimdk_msgs__msg__McAction__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McAction>);
    fn aimdk_msgs__msg__McAction__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McAction>, out_seq: *mut rosidl_runtime_rs::Sequence<McAction>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McAction
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 定义枚举字段

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McAction {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: i32,

}

impl McAction {
    /// 被动模式
    pub const PASSIVE_DEFAULT: i32 = 1;

    /// 软急停
    pub const SOFT_EMERGENCY_STOP: i32 = 2;

    /// 阻尼模式
    pub const DAMPING_DEFAULT: i32 = 3;

    /// 零力矩模式
    pub const ZERO_TORQUE_DEFAULT: i32 = 4;

    /// 位控站立模式
    pub const JOINT_DEFAULT: i32 = 100;

    /// 位控关节锁定模式
    pub const JOINT_FREEZE: i32 = 101;

    /// 力控站立模式
    pub const STAND_DEFAULT: i32 = 200;

    /// 站立+身体运动模式
    pub const STAND_BODY_CONTROL: i32 = 201;

    /// 行走模式
    pub const LOCOMOTION_DEFAULT: i32 = 300;

    /// 跑步模式
    pub const RUN_DEFAULT: i32 = 301;

    /// 越野模式
    pub const LOCOMOTION_STEP: i32 = 302;

    /// VR遥操模式
    pub const VR_REMOTE_CONTROLLER: i32 = 400;

    /// 技能类
    /// 坐下
    pub const SIT_DOWN_DEFAULT: i32 = 2000;

    /// 蹲下
    pub const CROUCH_DOWN_DEFAULT: i32 = 2002;

    /// 躺倒
    pub const LIE_DOWN_DEFAULT: i32 = 2004;

    /// 平躺站起
    pub const STAND_UP_DEFAULT: i32 = 2005;

    /// 上楼梯
    pub const ASCEND_STAIRS: i32 = 2006;

    /// 下楼梯
    pub const DESCEND_STAIRS: i32 = 2008;

}


impl Default for McAction {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McAction__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McAction__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McAction {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McAction__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McAction__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McAction__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McAction {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McAction where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McAction";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McAction() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McActionCommand() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McActionCommand__init(msg: *mut McActionCommand) -> bool;
    fn aimdk_msgs__msg__McActionCommand__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McActionCommand>, size: usize) -> bool;
    fn aimdk_msgs__msg__McActionCommand__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McActionCommand>);
    fn aimdk_msgs__msg__McActionCommand__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McActionCommand>, out_seq: *mut rosidl_runtime_rs::Sequence<McActionCommand>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McActionCommand
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// Action

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McActionCommand {

    // This member is not documented.
    #[allow(missing_docs)]
    pub action: super::super::msg::rmw::McAction,

    /// 描述
    pub action_desc: rosidl_runtime_rs::String,

}



impl Default for McActionCommand {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McActionCommand__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McActionCommand__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McActionCommand {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McActionCommand__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McActionCommand__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McActionCommand__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McActionCommand {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McActionCommand where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McActionCommand";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McActionCommand() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McActionInfo() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McActionInfo__init(msg: *mut McActionInfo) -> bool;
    fn aimdk_msgs__msg__McActionInfo__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McActionInfo>, size: usize) -> bool;
    fn aimdk_msgs__msg__McActionInfo__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McActionInfo>);
    fn aimdk_msgs__msg__McActionInfo__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McActionInfo>, out_seq: *mut rosidl_runtime_rs::Sequence<McActionInfo>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McActionInfo
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 当前运行的Action

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McActionInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub current_action: super::super::msg::rmw::McAction,

    /// 描述
    pub action_desc: rosidl_runtime_rs::String,

    /// Action状态
    pub status: super::super::msg::rmw::McActionStatus,

}



impl Default for McActionInfo {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McActionInfo__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McActionInfo__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McActionInfo {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McActionInfo__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McActionInfo__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McActionInfo__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McActionInfo {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McActionInfo where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McActionInfo";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McActionInfo() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McActionStatus() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McActionStatus__init(msg: *mut McActionStatus) -> bool;
    fn aimdk_msgs__msg__McActionStatus__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McActionStatus>, size: usize) -> bool;
    fn aimdk_msgs__msg__McActionStatus__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McActionStatus>);
    fn aimdk_msgs__msg__McActionStatus__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McActionStatus>, out_seq: *mut rosidl_runtime_rs::Sequence<McActionStatus>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McActionStatus
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 定义枚举字段

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McActionStatus {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: i32,

}

impl McActionStatus {
    /// 未知状态
    pub const IDLE: i32 = 0;

    /// 运行中
    pub const RUNNING: i32 = 100;

    /// 切换中
    pub const TRANSITION: i32 = 200;

}


impl Default for McActionStatus {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McActionStatus__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McActionStatus__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McActionStatus {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McActionStatus__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McActionStatus__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McActionStatus__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McActionStatus {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McActionStatus where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McActionStatus";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McActionStatus() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McCommonState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McCommonState__init(msg: *mut McCommonState) -> bool;
    fn aimdk_msgs__msg__McCommonState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McCommonState>, size: usize) -> bool;
    fn aimdk_msgs__msg__McCommonState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McCommonState>);
    fn aimdk_msgs__msg__McCommonState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McCommonState>, out_seq: *mut rosidl_runtime_rs::Sequence<McCommonState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McCommonState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// -----------------------------------------------------------------------------------
/// 机器人运控状态
/// -----------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McCommonState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,

    /// ------------ 输入源信息 ------------ #
    pub input_source: super::super::msg::rmw::McInputSource,

    /// ----------- Action 信息 ----------- #
    pub action_info: super::super::msg::rmw::McActionInfo,

    /// --------- 机器运行模型信息 ---------- #
    pub runtime_model: super::super::msg::rmw::McRuntimeModel,

    /// --------- 动作运行信息 ---------- #
    pub motion_status: super::super::msg::rmw::McMotionStatus,

    /// --------- 伺服控制运行信息 ---------- #
    pub servo_status: super::super::msg::rmw::McServoStatus,

    /// --------- 有限状态机状态 ---------- #
    pub fsm_state: super::super::msg::rmw::McFsmState,

    /// --------- 机器人姿态状态 ---------- #
    pub body_status: super::super::msg::rmw::McBodyPoseStatus,

    /// --------- 走跑速度状态 ---------- #
    pub speed_status: super::super::msg::rmw::McLocomotionSpeedStatus,

}



impl Default for McCommonState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McCommonState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McCommonState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McCommonState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McCommonState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McCommonState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McCommonState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McCommonState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McCommonState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McCommonState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McCommonState() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McBodyPoseStatus() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McBodyPoseStatus__init(msg: *mut McBodyPoseStatus) -> bool;
    fn aimdk_msgs__msg__McBodyPoseStatus__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McBodyPoseStatus>, size: usize) -> bool;
    fn aimdk_msgs__msg__McBodyPoseStatus__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McBodyPoseStatus>);
    fn aimdk_msgs__msg__McBodyPoseStatus__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McBodyPoseStatus>, out_seq: *mut rosidl_runtime_rs::Sequence<McBodyPoseStatus>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McBodyPoseStatus
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McBodyPoseStatus {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: i32,

}

impl McBodyPoseStatus {
    /// 未知
    pub const MC_BODY_POSE_UNKOWN: i32 = 0;

    /// 站立
    pub const MC_BODY_POSE_STAND: i32 = 1;

    /// 躺
    pub const MC_BODY_POSE_LIE_FACE_UP: i32 = 2;

    /// 趴
    pub const MC_BODY_POSE_LIE_FACE_DOWN: i32 = 3;

    /// 坐
    pub const MC_BODY_POSE_SIT: i32 = 4;

    /// 蹲
    pub const MC_BODY_POSE_SQUAT: i32 = 5;

}


impl Default for McBodyPoseStatus {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McBodyPoseStatus__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McBodyPoseStatus__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McBodyPoseStatus {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McBodyPoseStatus__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McBodyPoseStatus__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McBodyPoseStatus__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McBodyPoseStatus {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McBodyPoseStatus where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McBodyPoseStatus";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McBodyPoseStatus() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McFsmState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McFsmState__init(msg: *mut McFsmState) -> bool;
    fn aimdk_msgs__msg__McFsmState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McFsmState>, size: usize) -> bool;
    fn aimdk_msgs__msg__McFsmState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McFsmState>);
    fn aimdk_msgs__msg__McFsmState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McFsmState>, out_seq: *mut rosidl_runtime_rs::Sequence<McFsmState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McFsmState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// -----------------------------------------------------------------------------------
/// 机器人运控状态 - 有限状态机状态
/// -----------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McFsmState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub current_state: u32,

}

impl McFsmState {
    /// 未知状态
    pub const UNKNOWN: u32 = 0;

    /// 预备状态
    pub const STARTING: u32 = 1;

    /// 原地稳定状态
    pub const STABLE: u32 = 2;

    /// 行走状态
    pub const MOVING: u32 = 3;

    /// 安全状态
    pub const SAFE: u32 = 4;

    /// 特殊状态
    pub const SPECIAL: u32 = 5;

    /// 测试状态
    pub const TEST: u32 = 6;

}


impl Default for McFsmState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McFsmState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McFsmState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McFsmState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McFsmState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McFsmState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McFsmState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McFsmState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McFsmState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McFsmState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McFsmState() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McMotionStatus() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McMotionStatus__init(msg: *mut McMotionStatus) -> bool;
    fn aimdk_msgs__msg__McMotionStatus__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McMotionStatus>, size: usize) -> bool;
    fn aimdk_msgs__msg__McMotionStatus__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McMotionStatus>);
    fn aimdk_msgs__msg__McMotionStatus__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McMotionStatus>, out_seq: *mut rosidl_runtime_rs::Sequence<McMotionStatus>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McMotionStatus
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// -----------------------------------------------------------------------------------
/// 机器人运控状态 - 动作运行信息
/// -----------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McMotionStatus {
    /// 动作运行状态
    pub player_state: super::super::msg::rmw::McPlayerState,

    /// 控制区域
    pub control_area: super::super::msg::rmw::McControlArea,

    /// 动作名称
    pub motion: rosidl_runtime_rs::String,

    /// 动作类型
    pub type_: super::super::msg::rmw::McMotionType,

}



impl Default for McMotionStatus {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McMotionStatus__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McMotionStatus__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McMotionStatus {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McMotionStatus__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McMotionStatus__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McMotionStatus__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McMotionStatus {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McMotionStatus where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McMotionStatus";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McMotionStatus() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McServoStatus() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McServoStatus__init(msg: *mut McServoStatus) -> bool;
    fn aimdk_msgs__msg__McServoStatus__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McServoStatus>, size: usize) -> bool;
    fn aimdk_msgs__msg__McServoStatus__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McServoStatus>);
    fn aimdk_msgs__msg__McServoStatus__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McServoStatus>, out_seq: *mut rosidl_runtime_rs::Sequence<McServoStatus>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McServoStatus
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// -----------------------------------------------------------------------------------
/// 机器人运控状态 - 伺服控制运行状态
/// -----------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McServoStatus {
    /// --------- squat ---------
    /// 是否处于下蹲状态
    pub squat_enable: bool,

    /// squat range: 0.0 ~ -0.5
    /// 下蹲高度偏置
    pub squat_offset: f64,

    /// 下蹲上下限位
    pub squat_limit: u32,

    /// --------- head ---------
    /// yaw range: -0.38 ~ 0.38
    pub head_yaw_offset: f64,

    /// pitch range: -0.35 ~ 0.35
    pub head_pitch_offset: f64,

    /// --------- waist ---------
    /// yaw range: -3.43 ~ 2.382
    pub waist_yaw_offset: f64,

    /// pitch range: -0.314 ~ 0.314
    pub waist_pitch_offset: f64,

    /// roll range: -0.488 ~ 0.488
    pub waist_roll_offset: f64,

}

impl McServoStatus {
    /// 未到限位
    pub const BEFORE_LIMIT: u32 = 0;

    /// 下蹲到下限
    pub const LOWER_LIMIT: u32 = 1;

    /// 下蹲到上限
    pub const UPPER_LIMIT: u32 = 2;

}


impl Default for McServoStatus {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McServoStatus__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McServoStatus__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McServoStatus {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McServoStatus__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McServoStatus__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McServoStatus__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McServoStatus {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McServoStatus where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McServoStatus";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McServoStatus() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McLocomotionSpeedBounds() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McLocomotionSpeedBounds__init(msg: *mut McLocomotionSpeedBounds) -> bool;
    fn aimdk_msgs__msg__McLocomotionSpeedBounds__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McLocomotionSpeedBounds>, size: usize) -> bool;
    fn aimdk_msgs__msg__McLocomotionSpeedBounds__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McLocomotionSpeedBounds>);
    fn aimdk_msgs__msg__McLocomotionSpeedBounds__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McLocomotionSpeedBounds>, out_seq: *mut rosidl_runtime_rs::Sequence<McLocomotionSpeedBounds>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McLocomotionSpeedBounds
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McLocomotionSpeedBounds {
    /// maximum reverse speed (-)
    pub min_value: f64,

    /// maximum forward speed (+)
    pub max_value: f64,

}



impl Default for McLocomotionSpeedBounds {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McLocomotionSpeedBounds__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McLocomotionSpeedBounds__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McLocomotionSpeedBounds {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McLocomotionSpeedBounds__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McLocomotionSpeedBounds__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McLocomotionSpeedBounds__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McLocomotionSpeedBounds {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McLocomotionSpeedBounds where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McLocomotionSpeedBounds";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McLocomotionSpeedBounds() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McLocomotionSpeedMode() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McLocomotionSpeedMode__init(msg: *mut McLocomotionSpeedMode) -> bool;
    fn aimdk_msgs__msg__McLocomotionSpeedMode__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McLocomotionSpeedMode>, size: usize) -> bool;
    fn aimdk_msgs__msg__McLocomotionSpeedMode__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McLocomotionSpeedMode>);
    fn aimdk_msgs__msg__McLocomotionSpeedMode__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McLocomotionSpeedMode>, out_seq: *mut rosidl_runtime_rs::Sequence<McLocomotionSpeedMode>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McLocomotionSpeedMode
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McLocomotionSpeedMode {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: i32,

}

impl McLocomotionSpeedMode {
    /// zero speed
    pub const MC_LOCOMOTION_NONE_SPEED: i32 = 0;

    /// low speed
    pub const MC_LOCOMOTION_LOW_SPEED: i32 = 1;

    /// medium speed
    pub const MC_LOCOMOTION_MEIDUM_SPEED: i32 = 2;

    /// high speed
    pub const MC_LOCOMOTION_HIGH_SPEED: i32 = 3;

}


impl Default for McLocomotionSpeedMode {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McLocomotionSpeedMode__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McLocomotionSpeedMode__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McLocomotionSpeedMode {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McLocomotionSpeedMode__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McLocomotionSpeedMode__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McLocomotionSpeedMode__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McLocomotionSpeedMode {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McLocomotionSpeedMode where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McLocomotionSpeedMode";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McLocomotionSpeedMode() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McLocomotionSpeedStatus() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McLocomotionSpeedStatus__init(msg: *mut McLocomotionSpeedStatus) -> bool;
    fn aimdk_msgs__msg__McLocomotionSpeedStatus__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McLocomotionSpeedStatus>, size: usize) -> bool;
    fn aimdk_msgs__msg__McLocomotionSpeedStatus__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McLocomotionSpeedStatus>);
    fn aimdk_msgs__msg__McLocomotionSpeedStatus__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McLocomotionSpeedStatus>, out_seq: *mut rosidl_runtime_rs::Sequence<McLocomotionSpeedStatus>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McLocomotionSpeedStatus
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McLocomotionSpeedStatus {
    /// speed mode
    pub speed_mode: super::super::msg::rmw::McLocomotionSpeedMode,

    /// forward  (+ | front, - | back)
    pub forward_bounds: super::super::msg::rmw::McLocomotionSpeedBounds,

    /// lateral  (+ | left, - | right)
    pub lateral_bounds: super::super::msg::rmw::McLocomotionSpeedBounds,

    /// rotation (+ | left rotation, - | right rotation)
    pub angular_bounds: super::super::msg::rmw::McLocomotionSpeedBounds,

}



impl Default for McLocomotionSpeedStatus {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McLocomotionSpeedStatus__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McLocomotionSpeedStatus__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McLocomotionSpeedStatus {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McLocomotionSpeedStatus__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McLocomotionSpeedStatus__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McLocomotionSpeedStatus__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McLocomotionSpeedStatus {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McLocomotionSpeedStatus where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McLocomotionSpeedStatus";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McLocomotionSpeedStatus() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McControlArea() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McControlArea__init(msg: *mut McControlArea) -> bool;
    fn aimdk_msgs__msg__McControlArea__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McControlArea>, size: usize) -> bool;
    fn aimdk_msgs__msg__McControlArea__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McControlArea>);
    fn aimdk_msgs__msg__McControlArea__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McControlArea>, out_seq: *mut rosidl_runtime_rs::Sequence<McControlArea>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McControlArea
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McControlArea {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: i32,

}

impl McControlArea {
    /// 没有控制区域
    pub const NONE: i32 = 0;

    /// 左手
    pub const LEFT_HAND: i32 = 1;

    /// 右手
    pub const RIGHT_HAND: i32 = 2;

    /// 头部
    pub const HEAD: i32 = 4;

    /// 腰部
    pub const WAIST: i32 = 8;

}


impl Default for McControlArea {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McControlArea__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McControlArea__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McControlArea {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McControlArea__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McControlArea__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McControlArea__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McControlArea {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McControlArea where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McControlArea";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McControlArea() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McHandStatus() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McHandStatus__init(msg: *mut McHandStatus) -> bool;
    fn aimdk_msgs__msg__McHandStatus__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McHandStatus>, size: usize) -> bool;
    fn aimdk_msgs__msg__McHandStatus__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McHandStatus>);
    fn aimdk_msgs__msg__McHandStatus__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McHandStatus>, out_seq: *mut rosidl_runtime_rs::Sequence<McHandStatus>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McHandStatus
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 手部状态

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McHandStatus {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: i32,

}

impl McHandStatus {
    /// 灵巧手
    pub const OMNI_HAND: i32 = 1000;

    /// 夹爪
    pub const OMNI_PICKER: i32 = 2000;

}


impl Default for McHandStatus {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McHandStatus__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McHandStatus__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McHandStatus {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McHandStatus__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McHandStatus__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McHandStatus__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McHandStatus {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McHandStatus where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McHandStatus";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McHandStatus() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McInputAction() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McInputAction__init(msg: *mut McInputAction) -> bool;
    fn aimdk_msgs__msg__McInputAction__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McInputAction>, size: usize) -> bool;
    fn aimdk_msgs__msg__McInputAction__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McInputAction>);
    fn aimdk_msgs__msg__McInputAction__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McInputAction>, out_seq: *mut rosidl_runtime_rs::Sequence<McInputAction>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McInputAction
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 输入源操作

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McInputAction {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: i32,

}

impl McInputAction {
    /// 添加新的输入源
    pub const INPUTACTION_ADD: i32 = 1001;

    /// 修改输入源配置
    pub const INPUTACTION_MODIFY: i32 = 1002;

    /// 删除输入源
    pub const INPUTACTION_DELETE: i32 = 1003;

    /// 使能输入源
    pub const INPUTACTION_ENABLE: i32 = 2001;

    /// 下使能输入源
    pub const INPUTACTION_DISABLE: i32 = 2002;

}


impl Default for McInputAction {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McInputAction__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McInputAction__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McInputAction {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McInputAction__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McInputAction__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McInputAction__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McInputAction {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McInputAction where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McInputAction";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McInputAction() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McInputSource() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McInputSource__init(msg: *mut McInputSource) -> bool;
    fn aimdk_msgs__msg__McInputSource__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McInputSource>, size: usize) -> bool;
    fn aimdk_msgs__msg__McInputSource__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McInputSource>);
    fn aimdk_msgs__msg__McInputSource__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McInputSource>, out_seq: *mut rosidl_runtime_rs::Sequence<McInputSource>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McInputSource
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// -----------------------------------------------------------------------------------
/// 机器人运控状态 - 输入源信息
/// -----------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McInputSource {
    /// 输入源名称（rc/vr/app_proxy/interaction/pnc）
    pub name: rosidl_runtime_rs::String,

    /// 输入源优先级(0-100)
    pub priority: i32,

    /// 超时时间(ms), 默认 1000 ms
    pub timeout: i32,

}



impl Default for McInputSource {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McInputSource__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McInputSource__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McInputSource {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McInputSource__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McInputSource__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McInputSource__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McInputSource {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McInputSource where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McInputSource";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McInputSource() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McLocomotionVelocity() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McLocomotionVelocity__init(msg: *mut McLocomotionVelocity) -> bool;
    fn aimdk_msgs__msg__McLocomotionVelocity__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McLocomotionVelocity>, size: usize) -> bool;
    fn aimdk_msgs__msg__McLocomotionVelocity__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McLocomotionVelocity>);
    fn aimdk_msgs__msg__McLocomotionVelocity__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McLocomotionVelocity>, out_seq: *mut rosidl_runtime_rs::Sequence<McLocomotionVelocity>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McLocomotionVelocity
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 消息头

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McLocomotionVelocity {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,

    /// 输入源
    pub source: rosidl_runtime_rs::String,

    /// 前进速度 (m/s)
    /// 方向: +为前进, -为后退
    pub forward_velocity: f64,

    /// 侧移速度 (m/s)
    /// 方向: +为左移, -为右移
    pub lateral_velocity: f64,

    /// 旋转速度 (角速度) (m/s)
    /// 方向: +为左旋转, -为右旋转
    pub angular_velocity: f64,

}



impl Default for McLocomotionVelocity {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McLocomotionVelocity__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McLocomotionVelocity__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McLocomotionVelocity {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McLocomotionVelocity__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McLocomotionVelocity__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McLocomotionVelocity__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McLocomotionVelocity {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McLocomotionVelocity where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McLocomotionVelocity";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McLocomotionVelocity() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McMotionType() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McMotionType__init(msg: *mut McMotionType) -> bool;
    fn aimdk_msgs__msg__McMotionType__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McMotionType>, size: usize) -> bool;
    fn aimdk_msgs__msg__McMotionType__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McMotionType>);
    fn aimdk_msgs__msg__McMotionType__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McMotionType>, out_seq: *mut rosidl_runtime_rs::Sequence<McMotionType>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McMotionType
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McMotionType {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: i32,

}

impl McMotionType {
    /// NONE
    pub const NONE: i32 = 0;

    /// 动画，上肢动作
    pub const ANIMATION: i32 = 1;

    /// 模仿
    pub const MIMIC: i32 = 2;

    /// 基座
    pub const FOUNDATION: i32 = 3;

}


impl Default for McMotionType {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McMotionType__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McMotionType__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McMotionType {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McMotionType__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McMotionType__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McMotionType__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McMotionType {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McMotionType where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McMotionType";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McMotionType() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McPlayerState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McPlayerState__init(msg: *mut McPlayerState) -> bool;
    fn aimdk_msgs__msg__McPlayerState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McPlayerState>, size: usize) -> bool;
    fn aimdk_msgs__msg__McPlayerState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McPlayerState>);
    fn aimdk_msgs__msg__McPlayerState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McPlayerState>, out_seq: *mut rosidl_runtime_rs::Sequence<McPlayerState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McPlayerState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// -----------------------------------------------------------------------------------
/// 机器人运控状态 - 上肢动作运行状态
/// -----------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McPlayerState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: u32,

}

impl McPlayerState {
    /// 无上肢动作
    pub const IDLE: u32 = 0;

    /// IDLE 过渡至下一动作
    pub const PRE_PLAYING: u32 = 1;

    /// 上肢动作正在播放
    pub const PLAYING: u32 = 2;

    /// 打断当前动作过渡至下一动作
    pub const INTERRUPTING: u32 = 3;

    /// 播放错误状态
    pub const ERROR: u32 = 4;

}


impl Default for McPlayerState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McPlayerState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McPlayerState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McPlayerState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McPlayerState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McPlayerState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McPlayerState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McPlayerState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McPlayerState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McPlayerState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McPlayerState() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McPresetMotion() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McPresetMotion__init(msg: *mut McPresetMotion) -> bool;
    fn aimdk_msgs__msg__McPresetMotion__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McPresetMotion>, size: usize) -> bool;
    fn aimdk_msgs__msg__McPresetMotion__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McPresetMotion>);
    fn aimdk_msgs__msg__McPresetMotion__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McPresetMotion>, out_seq: *mut rosidl_runtime_rs::Sequence<McPresetMotion>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McPresetMotion
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 预设动作

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McPresetMotion {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: i32,

}

impl McPresetMotion {
    /// 抬手
    pub const RAISE_HAND: i32 = 1001;

    /// 挥手
    pub const WAVE_HAND: i32 = 1002;

    /// 握手
    pub const SHAKE_HAND: i32 = 1003;

    /// 飞吻
    pub const FLYING_KISS_HAND: i32 = 1004;

    /// 击掌
    pub const CLAP_HAND: i32 = 1008;

    /// 转身挥手
    pub const TURN_WAVE_HAND: i32 = 2001;

    /// 交互动作--鞠躬
    pub const INTERACTION_BOW: i32 = 3001;

    /// 交互动作--点赞
    pub const INTERACTION_LIKE: i32 = 3002;

    /// 交互动作--比YE
    pub const INTERACTION_YE: i32 = 3003;

    /// 交互动作--头顶比心
    pub const INTERACTION_SWEATHEART: i32 = 3004;

    /// 交互动作--敬礼
    pub const SALUTE: i32 = 1013;

    /// 交互动作--悲伤
    pub const INTERACTION_SAD: i32 = 3006;

    /// 交互动作--轻轻挥手
    pub const INTERACTION_LIGHTWAVE: i32 = 3007;

    /// 交互动作--拥抱
    pub const INTERACTION_HUG: i32 = 3008;

    /// 交互动作--胸前打叉
    pub const INTERACTION_HANDX: i32 = 3009;

    /// 交互动作--胸前挥手
    pub const INTERACTION_CHESTWAVE: i32 = 3010;

    /// 交互动作--加油
    pub const INTERACTION_CHEER: i32 = 3011;

    /// 交互动作--低空飞吻
    pub const INTERACTION_BLOWKISS: i32 = 3012;

    /// 交互动作--巴斯舞1
    pub const INTERACTION_BASSDANCE1: i32 = 3013;

    /// 交互动作--巴斯舞2
    pub const INTERACTION_BASSDANCE2: i32 = 3014;

    /// 交互动作--击掌
    pub const HITCLAP: i32 = 3015;

    /// 交互动作--说话手势
    pub const INTERACTION_SPEAK: i32 = 3016;

    /// 交互动作--碰拳
    pub const CLIPFIST: i32 = 1009;

    /// 交互动作--拍照姿势
    pub const INTERACTION_PHOTOPOSTURE: i32 = 3018;

    /// 交互动作--三连拍姿势
    pub const INTERACTION_PHOTOTRIPPLEPOSTURE: i32 = 3019;

    /// 头部动作--点头
    pub const POINT_HEAD: i32 = 4001;

    /// 头部动作--摇头
    pub const SHAKE_HEAD: i32 = 4002;

}


impl Default for McPresetMotion {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McPresetMotion__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McPresetMotion__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McPresetMotion {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McPresetMotion__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McPresetMotion__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McPresetMotion__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McPresetMotion {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McPresetMotion where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McPresetMotion";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McPresetMotion() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McRuntimeModel() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__McRuntimeModel__init(msg: *mut McRuntimeModel) -> bool;
    fn aimdk_msgs__msg__McRuntimeModel__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<McRuntimeModel>, size: usize) -> bool;
    fn aimdk_msgs__msg__McRuntimeModel__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<McRuntimeModel>);
    fn aimdk_msgs__msg__McRuntimeModel__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<McRuntimeModel>, out_seq: *mut rosidl_runtime_rs::Sequence<McRuntimeModel>) -> bool;
}

// Corresponds to aimdk_msgs__msg__McRuntimeModel
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// -----------------------------------------------------------------------------------
/// 机器人运控状态 - 运行模型信息
/// -----------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McRuntimeModel {
    /// 腰部状态
    pub waist_status: bool,

    /// 左手手部状态
    pub left_hand_status: super::super::msg::rmw::McHandStatus,

    /// 右手手部状态
    pub right_hand_status: super::super::msg::rmw::McHandStatus,

}



impl Default for McRuntimeModel {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__McRuntimeModel__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__McRuntimeModel__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for McRuntimeModel {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McRuntimeModel__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McRuntimeModel__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__McRuntimeModel__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for McRuntimeModel {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for McRuntimeModel where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/McRuntimeModel";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__McRuntimeModel() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__UpperBodyCommandArray() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__UpperBodyCommandArray__init(msg: *mut UpperBodyCommandArray) -> bool;
    fn aimdk_msgs__msg__UpperBodyCommandArray__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<UpperBodyCommandArray>, size: usize) -> bool;
    fn aimdk_msgs__msg__UpperBodyCommandArray__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<UpperBodyCommandArray>);
    fn aimdk_msgs__msg__UpperBodyCommandArray__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<UpperBodyCommandArray>, out_seq: *mut rosidl_runtime_rs::Sequence<UpperBodyCommandArray>) -> bool;
}

// Corresponds to aimdk_msgs__msg__UpperBodyCommandArray
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 上半身（头 + 双臂 + 手）关节/目标指令，供运动控制或下游分解为 HAL 关节命令。
/// 与 McBodyPose（躯干/站姿）正交：本消息侧重头、手臂与末端手的目标。

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct UpperBodyCommandArray {
    /// 消息头（时间戳、坐标系、序列号等）
    pub header: super::super::msg::rmw::MessageHeader,

    /// 指令来源标识，便于仲裁与调试（例如 teleop、planner、replay 等）
    pub source: rosidl_runtime_rs::String,

    /// 手部子模式，与 hand_pos 的语义一致，取值见下方 HAND_* 常量
    pub hand_sub_mode: u8,

    /// 头部关节目标位置，固定长度 2；元素顺序与具体机型 neck 定义一致（常见为两自由度）
    /// 单位：rad
    pub head_pos: [f64; 2],

    /// 双臂关节目标位置，固定长度 14：通常按「左臂 7 + 右臂 7」与机型臂链顺序一致
    /// 单位：rad
    pub arm_pos: [f64; 14],

    /// 手部目标：长度随 hand_sub_mode 与手型变化（夹爪开合度、灵巧手关节、手势参数等）
    /// 单位：依子模式约定（多为 rad 或归一化开合量）
    pub hand_pos: rosidl_runtime_rs::Sequence<f64>,

}

impl UpperBodyCommandArray {
    /// --- hand_sub_mode 取值（与 HAL/手部驱动约定对齐）---
    pub const HAND_CLAW_OPEN_CLOSE: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const HAND_DEXTEROUS_JOINT: u8 = 2;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const HAND_DEXTEROUS_GESTURE: u8 = 3;

}


impl Default for UpperBodyCommandArray {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__UpperBodyCommandArray__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__UpperBodyCommandArray__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for UpperBodyCommandArray {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__UpperBodyCommandArray__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__UpperBodyCommandArray__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__UpperBodyCommandArray__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for UpperBodyCommandArray {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for UpperBodyCommandArray where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/UpperBodyCommandArray";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__UpperBodyCommandArray() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HRPoint() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__HRPoint__init(msg: *mut HRPoint) -> bool;
    fn aimdk_msgs__msg__HRPoint__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<HRPoint>, size: usize) -> bool;
    fn aimdk_msgs__msg__HRPoint__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<HRPoint>);
    fn aimdk_msgs__msg__HRPoint__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<HRPoint>, out_seq: *mut rosidl_runtime_rs::Sequence<HRPoint>) -> bool;
}

// Corresponds to aimdk_msgs__msg__HRPoint
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// --------------------------------------------------------------------------------------------------------------
/// 高精度点的数据结构
/// --------------------------------------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct HRPoint {
    /// -------------------------------------------------------------
    /// 点位id
    pub point_id: i32,

    /// -------------------------------------------------------------
    /// 高精度点的实时位姿
    pub pose: geometry_msgs::msg::rmw::Pose,

    /// -------------------------------------------------------------
    /// 高精度点关联的二维码点坐标
    pub qr_list: rosidl_runtime_rs::Sequence<super::super::msg::rmw::QRCode>,

    /// -------------------------------------------------------------
    /// 是否是头部相机
    pub use_head: bool,

}



impl Default for HRPoint {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__HRPoint__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__HRPoint__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for HRPoint {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HRPoint__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HRPoint__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__HRPoint__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for HRPoint {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for HRPoint where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/HRPoint";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__HRPoint() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__NaviPoint() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__NaviPoint__init(msg: *mut NaviPoint) -> bool;
    fn aimdk_msgs__msg__NaviPoint__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<NaviPoint>, size: usize) -> bool;
    fn aimdk_msgs__msg__NaviPoint__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<NaviPoint>);
    fn aimdk_msgs__msg__NaviPoint__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<NaviPoint>, out_seq: *mut rosidl_runtime_rs::Sequence<NaviPoint>) -> bool;
}

// Corresponds to aimdk_msgs__msg__NaviPoint
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// --------------------------------------------------------------------------------------------------------------
/// 导航点的数据结构
/// --------------------------------------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct NaviPoint {
    /// -------------------------------------------------------------
    /// 点位id
    pub point_id: i32,

    /// -------------------------------------------------------------
    /// 导航点，二维坐标位姿
    pub navi_point: geometry_msgs::msg::rmw::Pose2D,

}



impl Default for NaviPoint {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__NaviPoint__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__NaviPoint__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for NaviPoint {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__NaviPoint__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__NaviPoint__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__NaviPoint__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for NaviPoint {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for NaviPoint where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/NaviPoint";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__NaviPoint() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__Path() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__Path__init(msg: *mut Path) -> bool;
    fn aimdk_msgs__msg__Path__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Path>, size: usize) -> bool;
    fn aimdk_msgs__msg__Path__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Path>);
    fn aimdk_msgs__msg__Path__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Path>, out_seq: *mut rosidl_runtime_rs::Sequence<Path>) -> bool;
}

// Corresponds to aimdk_msgs__msg__Path
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// --------------------------------------------------------------------------------------------------------------
/// 路径的数据结构
/// --------------------------------------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Path {
    /// -------------------------------------------------------------
    /// 路径id
    pub path_id: i32,

    /// -------------------------------------------------------------
    /// 导航点，二维坐标位姿
    pub points: rosidl_runtime_rs::Sequence<geometry_msgs::msg::rmw::Pose2D>,

}



impl Default for Path {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__Path__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__Path__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Path {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__Path__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__Path__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__Path__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Path {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Path where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/Path";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__Path() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__QRPoint() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__QRPoint__init(msg: *mut QRPoint) -> bool;
    fn aimdk_msgs__msg__QRPoint__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<QRPoint>, size: usize) -> bool;
    fn aimdk_msgs__msg__QRPoint__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<QRPoint>);
    fn aimdk_msgs__msg__QRPoint__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<QRPoint>, out_seq: *mut rosidl_runtime_rs::Sequence<QRPoint>) -> bool;
}

// Corresponds to aimdk_msgs__msg__QRPoint
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// --------------------------------------------------------------------------------------------------------------
/// 二维码点的数据结构
/// --------------------------------------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct QRPoint {
    /// -------------------------------------------------------------
    /// 点位id
    pub point_id: i32,

    /// -------------------------------------------------------------
    /// 二维码
    pub qr_code: super::super::msg::rmw::QRCode,

}



impl Default for QRPoint {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__QRPoint__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__QRPoint__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for QRPoint {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__QRPoint__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__QRPoint__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__QRPoint__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for QRPoint {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for QRPoint where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/QRPoint";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__QRPoint() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__Region() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__Region__init(msg: *mut Region) -> bool;
    fn aimdk_msgs__msg__Region__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Region>, size: usize) -> bool;
    fn aimdk_msgs__msg__Region__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Region>);
    fn aimdk_msgs__msg__Region__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Region>, out_seq: *mut rosidl_runtime_rs::Sequence<Region>) -> bool;
}

// Corresponds to aimdk_msgs__msg__Region
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// --------------------------------------------------------------------------------------------------------------
/// 拓扑结构的区域状态
/// --------------------------------------------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Region {
    /// -------------------------------------------------------------
    /// 区域类型
    pub type_: u8,

    /// -------------------------------------------------------------
    /// 区域绘制类型, closure代表封闭区域， lines代表折线
    pub drawing_type: u8,

    /// -------------------------------------------------------------
    /// 区域名字
    pub name: rosidl_runtime_rs::String,

    /// -------------------------------------------------------------
    /// 闭合多边形区域的有序顶点，首尾数据不重合
    pub polygon: geometry_msgs::msg::rmw::Polygon,

}

impl Region {

    // This constant is not documented.
    #[allow(missing_docs)]
    pub const REGION_UNDEFINED: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const REGION_WORKING_SPACE: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const REGION_VIRTUAL_WALL: u8 = 2;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const REGION_DRAWING_UNDEFINED: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const REGION_DRAWING_CLOSURE: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const REGION_DRAWING_LINES: u8 = 2;

}


impl Default for Region {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__Region__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__Region__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Region {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__Region__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__Region__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__Region__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Region {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Region where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/Region";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__Region() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__SmSystemState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__SmSystemState__init(msg: *mut SmSystemState) -> bool;
    fn aimdk_msgs__msg__SmSystemState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SmSystemState>, size: usize) -> bool;
    fn aimdk_msgs__msg__SmSystemState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SmSystemState>);
    fn aimdk_msgs__msg__SmSystemState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SmSystemState>, out_seq: *mut rosidl_runtime_rs::Sequence<SmSystemState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__SmSystemState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SmSystemState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,

    /// 系统状态
    pub cur_state: rosidl_runtime_rs::String,

    /// 系统当前情况
    pub cur_status: super::super::msg::rmw::SystemStatus,

}



impl Default for SmSystemState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__SmSystemState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__SmSystemState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SmSystemState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__SmSystemState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__SmSystemState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__SmSystemState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SmSystemState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SmSystemState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/SmSystemState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__SmSystemState() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__SystemStatus() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__SystemStatus__init(msg: *mut SystemStatus) -> bool;
    fn aimdk_msgs__msg__SystemStatus__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SystemStatus>, size: usize) -> bool;
    fn aimdk_msgs__msg__SystemStatus__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SystemStatus>);
    fn aimdk_msgs__msg__SystemStatus__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SystemStatus>, out_seq: *mut rosidl_runtime_rs::Sequence<SystemStatus>) -> bool;
}

// Corresponds to aimdk_msgs__msg__SystemStatus
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SystemStatus {

    // This member is not documented.
    #[allow(missing_docs)]
    pub value: u8,

}

impl SystemStatus {
    /// 起始态
    pub const IN_INITIAL: u8 = 0;

    /// 就绪态，可执行业务
    pub const IN_READY: u8 = 1;

    /// 迁移态，不可执行业务，拒绝迁移请求
    pub const IN_MOVE: u8 = 2;

    /// 回滚态，不可执行业务，拒绝迁移请求
    pub const IN_ROLLBACK: u8 = 3;

    /// 异常态，接收迁移请求
    pub const IN_FALLBACK: u8 = 4;

    /// 异常迁移态，不可执行业务，拒绝迁移请求
    pub const IN_FALLBACK_MOVE: u8 = 5;

}


impl Default for SystemStatus {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__SystemStatus__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__SystemStatus__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SystemStatus {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__SystemStatus__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__SystemStatus__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__SystemStatus__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SystemStatus {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SystemStatus where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/SystemStatus";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__SystemStatus() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__FixLineIntroState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__FixLineIntroState__init(msg: *mut FixLineIntroState) -> bool;
    fn aimdk_msgs__msg__FixLineIntroState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<FixLineIntroState>, size: usize) -> bool;
    fn aimdk_msgs__msg__FixLineIntroState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<FixLineIntroState>);
    fn aimdk_msgs__msg__FixLineIntroState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<FixLineIntroState>, out_seq: *mut rosidl_runtime_rs::Sequence<FixLineIntroState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__FixLineIntroState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 定义固定路线讲解任务状态

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct FixLineIntroState {
    /// 用户预设置任务的 id, 若未设置过 set_task_id = 0
    /// 用户预设置任务的别名, 若未设置过 set_task_name = ""
    pub set_task_id: u64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub set_task_name: rosidl_runtime_rs::String,

    /// 任务别名：用户取的任务别名
    /// 任务ID：全局唯一的id, 创建任务时生成(目前只有创建的导览任务):
    pub task_name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub task_id: u64,

    /// 地图别名：用户取的任务别名. 若当前任务依赖地图时字段有效
    /// 地图ID：全局唯一的id, 创建地图时生成:
    pub map_name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub map_id: u64,

    /// 剩余讲解点数量，若当前正在讲解，不包含当前讲解点
    pub rest_site_number: u32,

    /// 固定路线讲解任务状态
    pub fix_line_intro_state: u8,

    /// 当前目标点位 id
    /// 若[TM_FIX_LINE_INTRO_STATE_NAVI_TO_TARGET_POI], 当前插入POI任务-导航过程：id 为该 poi id
    /// 若[TM_FIX_LINE_INTRO_POI_ACTIONS], 当前插入POI任务-POI动作过程：id 为该 poi id
    /// 若[TM_FIX_LINE_INTRO_STATE_NAVI_TO_NEXT_SITE], 当前讲解任务-导航过程：id 为下一个 讲解点 id
    /// 若[TM_FIX_LINE_INTRO_STATE_SITE_ACTIONS], 当前讲解任务-动作过程：id 为当前 讲解点 id
    /// 若[TM_FIX_LINE_INTRO_STATE_NAVI_RETURN], 在返回待机点过程：id 无效（忽略该字段）
    pub cur_target_id: u64,

}

impl FixLineIntroState {

    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TM_FIX_LINE_INTRO_STATE_NAVI_TO_NEXT_SITE: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TM_FIX_LINE_INTRO_STATE_SITE_ACTIONS: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TM_FIX_LINE_INTRO_STATE_NAVI_RETURN: u8 = 2;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TM_FIX_LINE_INTRO_STATE_NAVI_TO_TARGET_POI: u8 = 3;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TM_FIX_LINE_INTRO_STATE_POI_ACTIONS: u8 = 4;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TM_FIX_LINE_INTRO_STATE_STANDBY_ACTIONS: u8 = 5;

}


impl Default for FixLineIntroState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__FixLineIntroState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__FixLineIntroState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for FixLineIntroState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__FixLineIntroState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__FixLineIntroState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__FixLineIntroState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for FixLineIntroState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for FixLineIntroState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/FixLineIntroState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__FixLineIntroState() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PilotState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__PilotState__init(msg: *mut PilotState) -> bool;
    fn aimdk_msgs__msg__PilotState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PilotState>, size: usize) -> bool;
    fn aimdk_msgs__msg__PilotState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PilotState>);
    fn aimdk_msgs__msg__PilotState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PilotState>, out_seq: *mut rosidl_runtime_rs::Sequence<PilotState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__PilotState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 定义领航任务状态

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PilotState {
    /// 目标点别名：若导航至POI，即POI别名； 若导航至讲解点，即讲解点别名
    /// 目标点ID：若导航至POI，即POI ID(创建POI时生成)； 若导航至讲解点，即讲解ID
    pub target_name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub target_id: u64,

    /// 仅在导航至讲解任务创建的讲解点时有效
    /// 讲解任务别名：用户取的任务别名
    /// 讲解任务ID
    pub intro_task_name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub intro_task_id: u64,

    /// 地图别名：用户取的任务别名. 若当前任务依赖地图时字段有效
    /// 地图ID：全局唯一的id, 创建地图时生成:
    pub map_name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub map_id: u64,

    /// 领航任务状态
    pub pilot_state: u8,

}

impl PilotState {

    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TM_PILOT_STATE_NAVI_TO_TARGET: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TM_PILOT_STATE_TARGET_ACTIONS: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TM_PILOT_STATE_NAVI_RETURN: u8 = 2;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TM_PILOT_STATE_STANDBY_ACTIONS: u8 = 3;

}


impl Default for PilotState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__PilotState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__PilotState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PilotState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PilotState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PilotState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PilotState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PilotState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PilotState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/PilotState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PilotState() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PncTaskRequest() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__PncTaskRequest__init(msg: *mut PncTaskRequest) -> bool;
    fn aimdk_msgs__msg__PncTaskRequest__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PncTaskRequest>, size: usize) -> bool;
    fn aimdk_msgs__msg__PncTaskRequest__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PncTaskRequest>);
    fn aimdk_msgs__msg__PncTaskRequest__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PncTaskRequest>, out_seq: *mut rosidl_runtime_rs::Sequence<PncTaskRequest>) -> bool;
}

// Corresponds to aimdk_msgs__msg__PncTaskRequest
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// PncTaskRequest.msg

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PncTaskRequest {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,

    /// 枚举定义 TASK_TYPE
    pub task_type: u8,

    /// 枚举定义 TASK_REQUEST
    pub task_request: u8,

    /// 枚举定义 PNC_MODE
    pub pnc_mode: u8,

    /// 任务ID：区分是导览路线，设定的任务点信息等
    pub task_id: u64,

    /// 地图ID：区分当前使用地图
    pub map_id: u64,

    /// 目标位姿                         # 枚举定义 TASK_STATUS
    pub target_pose: geometry_msgs::msg::rmw::PoseStamped,

    /// 指引线仅考虑<x,y>, target_pose设置为目标姿态(yaw)
    pub reference_line: rosidl_runtime_rs::Sequence<geometry_msgs::msg::rmw::Pose2D>,

    /// 目标范围半径, 当 target_pose 被占据时，用于判断该次导航的目标点是否可以到达
    pub target_pose_radius: f64,

    /// 最大运行速度
    pub max_forward_speed: f32,

    /// 群控模式，轨迹的路点位置
    pub trajectory_pos: rosidl_runtime_rs::Sequence<geometry_msgs::msg::rmw::Pose2D>,

    /// 群控模式，轨迹的路点速度vx vy wz的填入
    pub trajectory_vel: rosidl_runtime_rs::Sequence<geometry_msgs::msg::rmw::Twist>,

    /// orin板子上启动机器人行走行为树的系统时间戳
    pub play_timestamp: u64,

    /// 群控模式下行走轨迹的时长
    pub time_duration: u64,

    /// 64 byte 保留字段
    #[cfg_attr(feature = "serde", serde(with = "serde_big_array::BigArray"))]
    pub reserve_info: [u8; 64],

}

impl PncTaskRequest {
    /// ========== 枚举定义 TASK_TYPE ==========
    /// !!!! 增加枚举请在末尾增加，千万不要中间插入, 不要调换已有的顺序!!!!
    pub const TASK_TYPE_NONE: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_PLANNING_NAVI_TO_GOAL: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_PLANNING_NAVI_TO_POSE_2D: u8 = 2;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_LINEAR_NAVI_TO_RELATIVE: u8 = 3;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_LINEAR_NAVI_TO_GOAL: u8 = 4;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_LINEAR_NAVI_TO_POSE_2D: u8 = 5;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_DIRECT_NAVI_TO_RELATIVE_GOAL: u8 = 6;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_DIRECT_NAVI_TO_RELATIVE: u8 = 7;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_SPIN_TURN_AND_MOVE_FORWARD: u8 = 8;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_SPIN_TURN: u8 = 9;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_MOVE_FORWARD: u8 = 10;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_PRECISE_NAVI_TO_GOAL: u8 = 11;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_NO_MAP_FOLLOW: u8 = 12;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_AUTO_EXPLORE: u8 = 13;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_VOICE_CONTROL: u8 = 14;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_RELATIVE_TARGET_TRACKING: u8 = 15;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_PLANNING_NAVI_WITH_RL: u8 = 16;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_SWARM_CONTROL_NAVI_MODE: u8 = 17;

    /// ========== 枚举定义 TASK_REQUEST =========
    /// !!!! 增加枚举请在末尾增加，千万不要中间插入, 不要调换已有的顺序!!!!
    pub const TASK_REQUEST_NONE: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_REQUEST_START: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_REQUEST_STOP: u8 = 2;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_REQUEST_PAUSE: u8 = 3;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_REQUEST_RESUME: u8 = 4;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_REQUEST_STATUS_INQUIRY: u8 = 5;

    /// ========== 枚举定义 PNC_MODE ===============
    pub const NORMAL: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const NO_PERCEPTION: u8 = 1;

}


impl Default for PncTaskRequest {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__PncTaskRequest__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__PncTaskRequest__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PncTaskRequest {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PncTaskRequest__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PncTaskRequest__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PncTaskRequest__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PncTaskRequest {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PncTaskRequest where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/PncTaskRequest";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PncTaskRequest() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PncTaskResponse() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__PncTaskResponse__init(msg: *mut PncTaskResponse) -> bool;
    fn aimdk_msgs__msg__PncTaskResponse__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PncTaskResponse>, size: usize) -> bool;
    fn aimdk_msgs__msg__PncTaskResponse__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PncTaskResponse>);
    fn aimdk_msgs__msg__PncTaskResponse__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PncTaskResponse>, out_seq: *mut rosidl_runtime_rs::Sequence<PncTaskResponse>) -> bool;
}

// Corresponds to aimdk_msgs__msg__PncTaskResponse
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// PncTaskResponse.msg

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PncTaskResponse {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::MessageHeader,

    /// 枚举定义 TASK_TYPE
    pub task_type: u8,

    /// 同 header.sequence, 描述唯一的某一任务指令(在同一任务的TASK_STATUS中，task_id相同)
    pub task_id: u64,

    /// 地图ID：区分当前使用地图
    pub map_id: u64,

    /// 枚举定义 TASK_STATUS
    pub task_status: u8,

    /// 64 byte 保留字段
    #[cfg_attr(feature = "serde", serde(with = "serde_big_array::BigArray"))]
    pub reserve_info: [u8; 64],

}

impl PncTaskResponse {
    /// ========== 枚举定义 TASK_TYPE ==========
    pub const TASK_TYPE_NONE: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_PLANNING_NAVI_TO_GOAL: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_PLANNING_NAVI_TO_POSE_2D: u8 = 2;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_LINEAR_NAVI_TO_RELATIVE: u8 = 3;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_LINEAR_NAVI_TO_GOAL: u8 = 4;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_LINEAR_NAVI_TO_POSE_2D: u8 = 5;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_DIRECT_NAVI_TO_RELATIVE_GOAL: u8 = 6;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_DIRECT_NAVI_TO_RELATIVE: u8 = 7;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_SPIN_TURN_AND_MOVE_FORWARD: u8 = 8;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_SPIN_TURN: u8 = 9;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_MOVE_FORWARD: u8 = 10;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_PRECISE_NAVI_TO_GOAL: u8 = 11;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_NO_MAP_FOLLOW: u8 = 12;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_AUTO_EXPLORE: u8 = 13;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_VOICE_CONTROL: u8 = 14;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_RELATIVE_TARGET_TRACKING: u8 = 15;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_TYPE_PLANNING_NAVI_WITH_RL: u8 = 16;

    /// ========== 枚举定义 TASK_STATUS =========
    /// refs: https://agirobot.feishu.cn/wiki/MY9mwPTCVi19Q4kfCQtcAv69nub?larkTabName=space
    pub const TASK_STATUS_UNKONW: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_RUNNING: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_FAILED: u8 = 2;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_PAUSED: u8 = 3;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_FINISHED: u8 = 4;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_UNKNOW_BLOCK: u8 = 10;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_SPIN_BLOCK: u8 = 11;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_TRAJ_COLLISION_BLOCK: u8 = 12;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_CONTOLLER_COLLISION_BLOCK: u8 = 13;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_SPIN_BLOCK_WITH_HUMAN: u8 = 14;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_TRAJ_COLLISION_BLOCK_WITH_HUMAN: u8 = 15;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_CONTOLLER_COLLISION_BLOCK_WITH_HUMAN: u8 = 16;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_LOCAL_OPTIMAL_FAILED: u8 = 17;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_GOBAL_PATH_BLOCK: u8 = 18;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_RECOVERY_GLOBAL: u8 = 20;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_RECOVERY_LOCAL: u8 = 21;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_RECOVERY_TIMEOUT: u8 = 22;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_EXPLORE_TO_RECOVERY: u8 = 23;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_EXPLORE_SUCCESS: u8 = 24;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_EXPLORE_FAILED: u8 = 25;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_GOAL_BLOCK_CONTINUE: u8 = 30;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TASK_STATUS_GOAL_BLOCK_ABORT: u8 = 31;

}


impl Default for PncTaskResponse {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__PncTaskResponse__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__PncTaskResponse__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PncTaskResponse {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PncTaskResponse__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PncTaskResponse__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__PncTaskResponse__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PncTaskResponse {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PncTaskResponse where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/PncTaskResponse";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__PncTaskResponse() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__TaskMasterState() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__msg__TaskMasterState__init(msg: *mut TaskMasterState) -> bool;
    fn aimdk_msgs__msg__TaskMasterState__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<TaskMasterState>, size: usize) -> bool;
    fn aimdk_msgs__msg__TaskMasterState__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<TaskMasterState>);
    fn aimdk_msgs__msg__TaskMasterState__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<TaskMasterState>, out_seq: *mut rosidl_runtime_rs::Sequence<TaskMasterState>) -> bool;
}

// Corresponds to aimdk_msgs__msg__TaskMasterState
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 定义(顶层)主状态

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct TaskMasterState {
    /// 当前主状态
    pub main_state: u8,

    /// 当前子状态
    pub sub_state: u8,

    /// 当前SLAM状态
    pub slam_state: u8,

    /// 当前定位地图信息：
    /// [slam_state]=[SLAM_STATE_LOCALIZATION] 时字段有效
    pub loc_map_id: u64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub loc_map_name: rosidl_runtime_rs::String,

    /// 任意状态，用户预设置任务相关字段，总是有效：
    /// [main_state]=[TM_MAIN_STATE_FIX_LINE_INTRO]时，其他相关字段有效
    pub fix_line_intro_state: super::super::msg::rmw::FixLineIntroState,

    /// [main_state]=[TM_MAIN_STATE_PILOT]时字段有效：
    pub pilot_state: super::super::msg::rmw::PilotState,

    /// 保留信息
    pub reserve_info: rosidl_runtime_rs::String,

}

impl TaskMasterState {

    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TM_MAIN_STATE_IDLE: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TM_MAIN_STATE_RELOCALIZATION: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TM_MAIN_STATE_MAPPING: u8 = 2;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TM_MAIN_STATE_FIX_LINE_INTRO: u8 = 3;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TM_MAIN_STATE_RECORDING_PATH: u8 = 4;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const TM_MAIN_STATE_PILOT: u8 = 5;

    /// 定义(顶层)子状态
    pub const TM_SUB_STATE_NONE: u8 = 0;

    /// 长程任务：运行中
    pub const TM_SUB_STATE_RESUME: u8 = 1;

    /// 长程任务：暂停中
    pub const TM_SUB_STATE_PAUSE: u8 = 2;

    /// 定义SLAM状态
    pub const SLAM_STATE_IDLE: u8 = 0;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const SLAM_STATE_RELOCALIZATION: u8 = 1;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const SLAM_STATE_MAPPING: u8 = 2;


    // This constant is not documented.
    #[allow(missing_docs)]
    pub const SLAM_STATE_LOCALIZATION: u8 = 3;

}


impl Default for TaskMasterState {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__msg__TaskMasterState__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__msg__TaskMasterState__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for TaskMasterState {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__TaskMasterState__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__TaskMasterState__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__msg__TaskMasterState__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for TaskMasterState {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for TaskMasterState where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/msg/TaskMasterState";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__msg__TaskMasterState() }
  }
}


