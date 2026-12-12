#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__ExecuteActionResource_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__ExecuteActionResource_Request__init(msg: *mut ExecuteActionResource_Request) -> bool;
    fn aimdk_msgs__srv__ExecuteActionResource_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ExecuteActionResource_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__ExecuteActionResource_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ExecuteActionResource_Request>);
    fn aimdk_msgs__srv__ExecuteActionResource_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ExecuteActionResource_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<ExecuteActionResource_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__ExecuteActionResource_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ExecuteActionResource_Request {
    /// ----------------------------------------------------
    /// 请求头
    pub header: super::super::msg::rmw::CommonRequest,


    // This member is not documented.
    #[allow(missing_docs)]
    pub resource_key: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub resource_version: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub slaves: rosidl_runtime_rs::Sequence<super::super::msg::rmw::SlaveDevice>,

    /// 直接使用json
    pub meta: rosidl_runtime_rs::String,

}



impl Default for ExecuteActionResource_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__ExecuteActionResource_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__ExecuteActionResource_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ExecuteActionResource_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__ExecuteActionResource_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__ExecuteActionResource_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__ExecuteActionResource_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ExecuteActionResource_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ExecuteActionResource_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/ExecuteActionResource_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__ExecuteActionResource_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__ExecuteActionResource_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__ExecuteActionResource_Response__init(msg: *mut ExecuteActionResource_Response) -> bool;
    fn aimdk_msgs__srv__ExecuteActionResource_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ExecuteActionResource_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__ExecuteActionResource_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ExecuteActionResource_Response>);
    fn aimdk_msgs__srv__ExecuteActionResource_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ExecuteActionResource_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<ExecuteActionResource_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__ExecuteActionResource_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ExecuteActionResource_Response {
    /// ----------------------------------------------------
    /// 响应头
    pub header: super::super::msg::rmw::CommonResponse,

}



impl Default for ExecuteActionResource_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__ExecuteActionResource_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__ExecuteActionResource_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ExecuteActionResource_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__ExecuteActionResource_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__ExecuteActionResource_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__ExecuteActionResource_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ExecuteActionResource_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ExecuteActionResource_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/ExecuteActionResource_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__ExecuteActionResource_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetRobotResources_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetRobotResources_Request__init(msg: *mut GetRobotResources_Request) -> bool;
    fn aimdk_msgs__srv__GetRobotResources_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetRobotResources_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetRobotResources_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetRobotResources_Request>);
    fn aimdk_msgs__srv__GetRobotResources_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetRobotResources_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetRobotResources_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetRobotResources_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetRobotResources_Request {
    /// ----------------------------------------------------
    /// 请求头
    pub header: super::super::msg::rmw::CommonRequest,

}



impl Default for GetRobotResources_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetRobotResources_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetRobotResources_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetRobotResources_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetRobotResources_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetRobotResources_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetRobotResources_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetRobotResources_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetRobotResources_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetRobotResources_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetRobotResources_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetRobotResources_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetRobotResources_Response__init(msg: *mut GetRobotResources_Response) -> bool;
    fn aimdk_msgs__srv__GetRobotResources_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetRobotResources_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetRobotResources_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetRobotResources_Response>);
    fn aimdk_msgs__srv__GetRobotResources_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetRobotResources_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetRobotResources_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetRobotResources_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetRobotResources_Response {
    /// ----------------------------------------------------
    /// 响应头
    pub header: super::super::msg::rmw::CommonResponse,

    /// ----------------------------------------------------
    /// 机上资源信息
    pub robot_resources: rosidl_runtime_rs::Sequence<super::super::msg::rmw::RobotResource>,

}



impl Default for GetRobotResources_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetRobotResources_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetRobotResources_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetRobotResources_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetRobotResources_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetRobotResources_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetRobotResources_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetRobotResources_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetRobotResources_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetRobotResources_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetRobotResources_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GroupControlTimeSync_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GroupControlTimeSync_Request__init(msg: *mut GroupControlTimeSync_Request) -> bool;
    fn aimdk_msgs__srv__GroupControlTimeSync_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GroupControlTimeSync_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__GroupControlTimeSync_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GroupControlTimeSync_Request>);
    fn aimdk_msgs__srv__GroupControlTimeSync_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GroupControlTimeSync_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GroupControlTimeSync_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GroupControlTimeSync_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GroupControlTimeSync_Request {
    /// ----------------------------------------------------
    /// 请求头
    pub header: super::super::msg::rmw::CommonRequest,

    /// ----------------------------------------------------
    /// 群控从节点
    pub slaves: rosidl_runtime_rs::Sequence<super::super::msg::rmw::SlaveDevice>,

}



impl Default for GroupControlTimeSync_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GroupControlTimeSync_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GroupControlTimeSync_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GroupControlTimeSync_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GroupControlTimeSync_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GroupControlTimeSync_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GroupControlTimeSync_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GroupControlTimeSync_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GroupControlTimeSync_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GroupControlTimeSync_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GroupControlTimeSync_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GroupControlTimeSync_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GroupControlTimeSync_Response__init(msg: *mut GroupControlTimeSync_Response) -> bool;
    fn aimdk_msgs__srv__GroupControlTimeSync_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GroupControlTimeSync_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__GroupControlTimeSync_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GroupControlTimeSync_Response>);
    fn aimdk_msgs__srv__GroupControlTimeSync_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GroupControlTimeSync_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GroupControlTimeSync_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GroupControlTimeSync_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GroupControlTimeSync_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::CommonResponse,

    /// 错误码
    pub error_code: i32,

    /// 错误信息
    pub error_msg: rosidl_runtime_rs::String,

}



impl Default for GroupControlTimeSync_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GroupControlTimeSync_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GroupControlTimeSync_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GroupControlTimeSync_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GroupControlTimeSync_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GroupControlTimeSync_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GroupControlTimeSync_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GroupControlTimeSync_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GroupControlTimeSync_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GroupControlTimeSync_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GroupControlTimeSync_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayEmoji_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__PlayEmoji_Request__init(msg: *mut PlayEmoji_Request) -> bool;
    fn aimdk_msgs__srv__PlayEmoji_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayEmoji_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__PlayEmoji_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayEmoji_Request>);
    fn aimdk_msgs__srv__PlayEmoji_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayEmoji_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayEmoji_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__PlayEmoji_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayEmoji_Request {
    /// --------------------------------------------------------------------------------------------------------------
    /// 输入表情参数单独控制灯光播放
    /// --------------------------------------------------------------------------------------------------------------
    /// ----------------------------------------------------
    /// 请求头
    pub header: super::super::msg::rmw::CommonRequest,

    /// ----------------------------------------------------
    ///  表情 id
    pub emotion_id: u8,

    /// ----------------------------------------------------
    /// 播放模式枚举
    pub mode: u8,

    /// ----------------------------------------------------
    /// 播放优先级
    pub priority: i32,

}

impl PlayEmoji_Request {
    /// 表情枚举
    /// 未知
    pub const EMOTION_UNKNOWN: u8 = 0;

    /// 眨眼
    pub const EMOTION_IDLE_BLINK: u8 = 1;

    /// 平静-眼睛变化
    pub const EMOTION_IDLE_CALM_1: u8 = 10;

    /// 平静-眼睛变化
    pub const EMOTION_IDLE_CALM_2: u8 = 11;

    /// 平静-游戏
    pub const EMOTION_IDLE_GAME: u8 = 20;

    /// 平静-卖萌
    pub const EMOTION_IDLE_CUTE_1: u8 = 30;

    /// 平静-卖萌
    pub const EMOTION_IDLE_CUTE_2: u8 = 31;

    /// 平静-卖萌
    pub const EMOTION_IDLE_CUTE_3: u8 = 32;

    /// 平静-卖萌
    pub const EMOTION_IDLE_CUTE_4: u8 = 33;

    /// 闭上眼
    pub const EMOTION_EYE_CLOSE: u8 = 40;

    /// 睁开眼
    pub const EMOTION_EYE_OPEN: u8 = 50;

    /// 无聊
    pub const EMOTION_EYE_BORING_1: u8 = 60;

    /// 异常
    pub const EMOTION_EYE_ABNORMAL: u8 = 70;

    /// 睡着
    pub const EMOTION_EYE_SLEEPY: u8 = 80;

    /// 快乐
    pub const EMOTION_EYE_HAPPY: u8 = 90;

    /// 加倍开心
    pub const EMOTION_EYE_EXTREMEHAPPY_1: u8 = 100;

    /// 狂喜
    pub const EMOTION_EYE_EXTREMEHAPPY_2: u8 = 101;

    /// 悲伤
    pub const EMOTION_EYE_SAD: u8 = 110;

    /// 同情
    pub const EMOTION_EYE_SYMPATHY: u8 = 120;

    /// 疑惑
    pub const EMOTION_EYE_CONFUSE: u8 = 130;

    /// 震惊
    pub const EMOTION_EYE_SHOCK: u8 = 140;

    /// 撒娇
    pub const EMOTION_EYE_ACTCUTE: u8 = 150;

    /// 严肃
    pub const EMOTION_EYE_SERIOUS: u8 = 160;

    /// 思考
    pub const EMOTION_EYE_THINKING: u8 = 170;

    /// 愤怒
    pub const EMOTION_EYE_ANGRY: u8 = 180;

    /// 加倍愤怒
    pub const EMOTION_EYE_EXTREMEANGRY: u8 = 190;

    /// 崇拜
    pub const EMOTION_EYE_ADORE: u8 = 200;

    /// 加倍崇拜
    pub const EMOTION_EYE_EXTREMEADORE: u8 = 210;

    /// 充电
    pub const EMOTION_EYE_CHARGE: u8 = 220;

    /// 仅播放一次
    pub const EMOTION_MODE_ONCE: u8 = 1;

    /// 循环播放
    pub const EMOTION_MODE_LOOP: u8 = 2;

}


impl Default for PlayEmoji_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__PlayEmoji_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__PlayEmoji_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayEmoji_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayEmoji_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayEmoji_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayEmoji_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayEmoji_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayEmoji_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/PlayEmoji_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayEmoji_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayEmoji_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__PlayEmoji_Response__init(msg: *mut PlayEmoji_Response) -> bool;
    fn aimdk_msgs__srv__PlayEmoji_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayEmoji_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__PlayEmoji_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayEmoji_Response>);
    fn aimdk_msgs__srv__PlayEmoji_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayEmoji_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayEmoji_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__PlayEmoji_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayEmoji_Response {
    /// ---------------------------------------------------- resp
    /// 响应头
    pub header: super::super::msg::rmw::CommonResponse,

    /// -----------------------------------------------------
    ///  是否控制成功
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for PlayEmoji_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__PlayEmoji_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__PlayEmoji_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayEmoji_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayEmoji_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayEmoji_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayEmoji_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayEmoji_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayEmoji_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/PlayEmoji_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayEmoji_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayEmojiGroup_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__PlayEmojiGroup_Request__init(msg: *mut PlayEmojiGroup_Request) -> bool;
    fn aimdk_msgs__srv__PlayEmojiGroup_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayEmojiGroup_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__PlayEmojiGroup_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayEmojiGroup_Request>);
    fn aimdk_msgs__srv__PlayEmojiGroup_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayEmojiGroup_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayEmojiGroup_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__PlayEmojiGroup_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayEmojiGroup_Request {
    /// ----------------------------------------------------
    /// 请求头
    pub header: super::super::msg::rmw::CommonRequest,

    /// ----------------------------------------------------
    ///  表情 id 列表
    pub emotion_ids: rosidl_runtime_rs::Sequence<u8>,

    /// ----------------------------------------------------
    /// 播放模式枚举
    pub mode: u8,

    /// ----------------------------------------------------
    /// 播放优先级
    pub priority: i32,

}

impl PlayEmojiGroup_Request {
    /// 表情枚举
    /// 未知
    pub const EMOTION_UNKNOWN: u8 = 0;

    /// 眨眼
    pub const EMOTION_IDLE_BLINK: u8 = 1;

    /// 平静-眼睛变化
    pub const EMOTION_IDLE_CALM_1: u8 = 10;

    /// 平静-眼睛变化
    pub const EMOTION_IDLE_CALM_2: u8 = 11;

    /// 平静-游戏
    pub const EMOTION_IDLE_GAME: u8 = 20;

    /// 平静-卖萌
    pub const EMOTION_IDLE_CUTE_1: u8 = 30;

    /// 平静-卖萌
    pub const EMOTION_IDLE_CUTE_2: u8 = 31;

    /// 平静-卖萌
    pub const EMOTION_IDLE_CUTE_3: u8 = 32;

    /// 平静-卖萌
    pub const EMOTION_IDLE_CUTE_4: u8 = 33;

    /// 闭上眼
    pub const EMOTION_EYE_CLOSE: u8 = 40;

    /// 睁开眼
    pub const EMOTION_EYE_OPEN: u8 = 50;

    /// 无聊
    pub const EMOTION_EYE_BORING_1: u8 = 60;

    /// 异常
    pub const EMOTION_EYE_ABNORMAL: u8 = 70;

    /// 睡着
    pub const EMOTION_EYE_SLEEPY: u8 = 80;

    /// 快乐
    pub const EMOTION_EYE_HAPPY: u8 = 90;

    /// 加倍开心
    pub const EMOTION_EYE_EXTREMEHAPPY_1: u8 = 100;

    /// 狂喜
    pub const EMOTION_EYE_EXTREMEHAPPY_2: u8 = 101;

    /// 悲伤
    pub const EMOTION_EYE_SAD: u8 = 110;

    /// 同情
    pub const EMOTION_EYE_SYMPATHY: u8 = 120;

    /// 疑惑
    pub const EMOTION_EYE_CONFUSE: u8 = 130;

    /// 震惊
    pub const EMOTION_EYE_SHOCK: u8 = 140;

    /// 撒娇
    pub const EMOTION_EYE_ACTCUTE: u8 = 150;

    /// 严肃
    pub const EMOTION_EYE_SERIOUS: u8 = 160;

    /// 思考
    pub const EMOTION_EYE_THINKING: u8 = 170;

    /// 愤怒
    pub const EMOTION_EYE_ANGRY: u8 = 180;

    /// 加倍愤怒
    pub const EMOTION_EYE_EXTREMEANGRY: u8 = 190;

    /// 崇拜
    pub const EMOTION_EYE_ADORE: u8 = 200;

    /// 加倍崇拜
    pub const EMOTION_EYE_EXTREMEADORE: u8 = 210;

    /// 充电
    pub const EMOTION_EYE_CHARGE: u8 = 220;

    /// 仅播放一次
    pub const EMOTION_MODE_ONCE: u8 = 1;

    /// 循环播放
    pub const EMOTION_MODE_LOOP: u8 = 2;

}


impl Default for PlayEmojiGroup_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__PlayEmojiGroup_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__PlayEmojiGroup_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayEmojiGroup_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayEmojiGroup_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayEmojiGroup_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayEmojiGroup_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayEmojiGroup_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayEmojiGroup_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/PlayEmojiGroup_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayEmojiGroup_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayEmojiGroup_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__PlayEmojiGroup_Response__init(msg: *mut PlayEmojiGroup_Response) -> bool;
    fn aimdk_msgs__srv__PlayEmojiGroup_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayEmojiGroup_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__PlayEmojiGroup_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayEmojiGroup_Response>);
    fn aimdk_msgs__srv__PlayEmojiGroup_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayEmojiGroup_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayEmojiGroup_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__PlayEmojiGroup_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayEmojiGroup_Response {
    /// ---------------------------------------------------- resp
    /// 响应头
    pub header: super::super::msg::rmw::CommonResponse,

    /// -----------------------------------------------------
    ///  是否控制成功
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for PlayEmojiGroup_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__PlayEmojiGroup_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__PlayEmojiGroup_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayEmojiGroup_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayEmojiGroup_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayEmojiGroup_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayEmojiGroup_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayEmojiGroup_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayEmojiGroup_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/PlayEmojiGroup_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayEmojiGroup_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayVideo_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__PlayVideo_Request__init(msg: *mut PlayVideo_Request) -> bool;
    fn aimdk_msgs__srv__PlayVideo_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayVideo_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__PlayVideo_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayVideo_Request>);
    fn aimdk_msgs__srv__PlayVideo_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayVideo_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayVideo_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__PlayVideo_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayVideo_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::CommonRequest,

    /// ----------------------------------------------------
    /// 视频路径
    /// ----------------------------------------------------
    pub video_path: rosidl_runtime_rs::String,

    /// ----------------------------------------------------
    /// 播放模式枚举
    pub mode: u8,

    /// ----------------------------------------------------
    /// 播放优先级
    pub priority: i32,

}

impl PlayVideo_Request {
    /// 仅播放一次
    pub const EMOTION_MODE_ONCE: u8 = 1;

    /// 循环播放
    pub const EMOTION_MODE_LOOP: u8 = 2;

}


impl Default for PlayVideo_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__PlayVideo_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__PlayVideo_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayVideo_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayVideo_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayVideo_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayVideo_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayVideo_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayVideo_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/PlayVideo_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayVideo_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayVideo_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__PlayVideo_Response__init(msg: *mut PlayVideo_Response) -> bool;
    fn aimdk_msgs__srv__PlayVideo_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayVideo_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__PlayVideo_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayVideo_Response>);
    fn aimdk_msgs__srv__PlayVideo_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayVideo_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayVideo_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__PlayVideo_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayVideo_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::CommonResponse,


    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for PlayVideo_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__PlayVideo_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__PlayVideo_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayVideo_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayVideo_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayVideo_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayVideo_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayVideo_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayVideo_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/PlayVideo_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayVideo_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayVideoGroup_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__PlayVideoGroup_Request__init(msg: *mut PlayVideoGroup_Request) -> bool;
    fn aimdk_msgs__srv__PlayVideoGroup_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayVideoGroup_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__PlayVideoGroup_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayVideoGroup_Request>);
    fn aimdk_msgs__srv__PlayVideoGroup_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayVideoGroup_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayVideoGroup_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__PlayVideoGroup_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayVideoGroup_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::CommonRequest,

    /// ----------------------------------------------------
    /// 视频路径列表
    /// ----------------------------------------------------
    pub video_path_list: rosidl_runtime_rs::Sequence<rosidl_runtime_rs::String>,

    /// ----------------------------------------------------
    /// 播放模式枚举
    pub mode: u8,

    /// ----------------------------------------------------
    /// 播放优先级
    pub priority: i32,

}

impl PlayVideoGroup_Request {
    /// 仅播放一次
    pub const EMOTION_MODE_ONCE: u8 = 1;

    /// 循环播放
    pub const EMOTION_MODE_LOOP: u8 = 2;

}


impl Default for PlayVideoGroup_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__PlayVideoGroup_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__PlayVideoGroup_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayVideoGroup_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayVideoGroup_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayVideoGroup_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayVideoGroup_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayVideoGroup_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayVideoGroup_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/PlayVideoGroup_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayVideoGroup_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayVideoGroup_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__PlayVideoGroup_Response__init(msg: *mut PlayVideoGroup_Response) -> bool;
    fn aimdk_msgs__srv__PlayVideoGroup_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayVideoGroup_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__PlayVideoGroup_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayVideoGroup_Response>);
    fn aimdk_msgs__srv__PlayVideoGroup_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayVideoGroup_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayVideoGroup_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__PlayVideoGroup_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayVideoGroup_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::CommonResponse,


    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for PlayVideoGroup_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__PlayVideoGroup_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__PlayVideoGroup_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayVideoGroup_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayVideoGroup_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayVideoGroup_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayVideoGroup_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayVideoGroup_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayVideoGroup_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/PlayVideoGroup_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayVideoGroup_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__AbandonAudioFocus_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__AbandonAudioFocus_Request__init(msg: *mut AbandonAudioFocus_Request) -> bool;
    fn aimdk_msgs__srv__AbandonAudioFocus_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<AbandonAudioFocus_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__AbandonAudioFocus_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<AbandonAudioFocus_Request>);
    fn aimdk_msgs__srv__AbandonAudioFocus_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<AbandonAudioFocus_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<AbandonAudioFocus_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__AbandonAudioFocus_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AbandonAudioFocus_Request {
    /// 请求头
    pub request: super::super::msg::rmw::CommonRequest,

    /// 请求焦点信息
    pub focus_requester: super::super::msg::rmw::FocusRequester,

}



impl Default for AbandonAudioFocus_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__AbandonAudioFocus_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__AbandonAudioFocus_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for AbandonAudioFocus_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__AbandonAudioFocus_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__AbandonAudioFocus_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__AbandonAudioFocus_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for AbandonAudioFocus_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for AbandonAudioFocus_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/AbandonAudioFocus_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__AbandonAudioFocus_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__AbandonAudioFocus_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__AbandonAudioFocus_Response__init(msg: *mut AbandonAudioFocus_Response) -> bool;
    fn aimdk_msgs__srv__AbandonAudioFocus_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<AbandonAudioFocus_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__AbandonAudioFocus_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<AbandonAudioFocus_Response>);
    fn aimdk_msgs__srv__AbandonAudioFocus_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<AbandonAudioFocus_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<AbandonAudioFocus_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__AbandonAudioFocus_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AbandonAudioFocus_Response {
    /// ----------------------------------------------------
    /// response
    /// 响应头
    pub reponse: super::super::msg::rmw::CommonResponse,

    /// 请求结果
    pub focus_response: super::super::msg::rmw::FocusResponse,

}



impl Default for AbandonAudioFocus_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__AbandonAudioFocus_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__AbandonAudioFocus_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for AbandonAudioFocus_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__AbandonAudioFocus_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__AbandonAudioFocus_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__AbandonAudioFocus_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for AbandonAudioFocus_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for AbandonAudioFocus_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/AbandonAudioFocus_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__AbandonAudioFocus_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMute_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetMute_Request__init(msg: *mut GetMute_Request) -> bool;
    fn aimdk_msgs__srv__GetMute_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMute_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetMute_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMute_Request>);
    fn aimdk_msgs__srv__GetMute_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMute_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMute_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetMute_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMute_Request {
    /// 请求头
    pub request: super::super::msg::rmw::CommonRequest,

}



impl Default for GetMute_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetMute_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetMute_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMute_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMute_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMute_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMute_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMute_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMute_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetMute_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMute_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMute_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetMute_Response__init(msg: *mut GetMute_Response) -> bool;
    fn aimdk_msgs__srv__GetMute_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMute_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetMute_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMute_Response>);
    fn aimdk_msgs__srv__GetMute_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMute_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMute_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetMute_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMute_Response {
    /// ----------------------------------------------------
    /// response
    /// 响应头
    pub reponse: super::super::msg::rmw::CommonResponse,

    /// 当前静音状态
    pub is_mute: bool,

}



impl Default for GetMute_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetMute_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetMute_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMute_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMute_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMute_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMute_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMute_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMute_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetMute_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMute_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetVolume_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetVolume_Request__init(msg: *mut GetVolume_Request) -> bool;
    fn aimdk_msgs__srv__GetVolume_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetVolume_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetVolume_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetVolume_Request>);
    fn aimdk_msgs__srv__GetVolume_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetVolume_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetVolume_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetVolume_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetVolume_Request {
    /// 请求头
    pub request: super::super::msg::rmw::CommonRequest,

}



impl Default for GetVolume_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetVolume_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetVolume_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetVolume_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetVolume_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetVolume_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetVolume_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetVolume_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetVolume_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetVolume_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetVolume_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetVolume_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetVolume_Response__init(msg: *mut GetVolume_Response) -> bool;
    fn aimdk_msgs__srv__GetVolume_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetVolume_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetVolume_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetVolume_Response>);
    fn aimdk_msgs__srv__GetVolume_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetVolume_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetVolume_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetVolume_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetVolume_Response {
    /// ----------------------------------------------------
    /// response
    /// 响应头
    pub reponse: super::super::msg::rmw::CommonResponse,

    /// 当前音量（0~100）
    pub audio_volume: u32,

}



impl Default for GetVolume_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetVolume_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetVolume_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetVolume_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetVolume_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetVolume_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetVolume_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetVolume_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetVolume_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetVolume_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetVolume_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayAudioFile_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__PlayAudioFile_Request__init(msg: *mut PlayAudioFile_Request) -> bool;
    fn aimdk_msgs__srv__PlayAudioFile_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayAudioFile_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__PlayAudioFile_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayAudioFile_Request>);
    fn aimdk_msgs__srv__PlayAudioFile_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayAudioFile_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayAudioFile_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__PlayAudioFile_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayAudioFile_Request {
    /// 请求头
    pub request: super::super::msg::rmw::CommonRequest,

    /// 必要项，文件信息
    pub file: super::super::msg::rmw::AudioFile,

    /// 可选项，指定时刻播放，默认立即播放
    pub play_stamps: builtin_interfaces::msg::rmw::Time,

}



impl Default for PlayAudioFile_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__PlayAudioFile_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__PlayAudioFile_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayAudioFile_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayAudioFile_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayAudioFile_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayAudioFile_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayAudioFile_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayAudioFile_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/PlayAudioFile_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayAudioFile_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayAudioFile_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__PlayAudioFile_Response__init(msg: *mut PlayAudioFile_Response) -> bool;
    fn aimdk_msgs__srv__PlayAudioFile_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayAudioFile_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__PlayAudioFile_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayAudioFile_Response>);
    fn aimdk_msgs__srv__PlayAudioFile_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayAudioFile_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayAudioFile_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__PlayAudioFile_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayAudioFile_Response {
    /// ----------------------------------------------------
    /// response
    /// 响应头
    pub reponse: super::super::msg::rmw::CommonResponse,

}



impl Default for PlayAudioFile_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__PlayAudioFile_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__PlayAudioFile_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayAudioFile_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayAudioFile_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayAudioFile_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayAudioFile_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayAudioFile_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayAudioFile_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/PlayAudioFile_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayAudioFile_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__RequestAudioFocus_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__RequestAudioFocus_Request__init(msg: *mut RequestAudioFocus_Request) -> bool;
    fn aimdk_msgs__srv__RequestAudioFocus_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RequestAudioFocus_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__RequestAudioFocus_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RequestAudioFocus_Request>);
    fn aimdk_msgs__srv__RequestAudioFocus_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RequestAudioFocus_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<RequestAudioFocus_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__RequestAudioFocus_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RequestAudioFocus_Request {
    /// 请求头
    pub request: super::super::msg::rmw::CommonRequest,

    /// 请求焦点信息
    pub focus_requester: super::super::msg::rmw::FocusRequester,

}



impl Default for RequestAudioFocus_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__RequestAudioFocus_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__RequestAudioFocus_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RequestAudioFocus_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__RequestAudioFocus_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__RequestAudioFocus_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__RequestAudioFocus_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RequestAudioFocus_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RequestAudioFocus_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/RequestAudioFocus_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__RequestAudioFocus_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__RequestAudioFocus_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__RequestAudioFocus_Response__init(msg: *mut RequestAudioFocus_Response) -> bool;
    fn aimdk_msgs__srv__RequestAudioFocus_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RequestAudioFocus_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__RequestAudioFocus_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RequestAudioFocus_Response>);
    fn aimdk_msgs__srv__RequestAudioFocus_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RequestAudioFocus_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<RequestAudioFocus_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__RequestAudioFocus_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RequestAudioFocus_Response {
    /// ----------------------------------------------------
    /// response
    /// 响应头
    pub reponse: super::super::msg::rmw::CommonResponse,

    /// 请求结果
    pub focus_response: super::super::msg::rmw::FocusResponse,

}



impl Default for RequestAudioFocus_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__RequestAudioFocus_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__RequestAudioFocus_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RequestAudioFocus_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__RequestAudioFocus_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__RequestAudioFocus_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__RequestAudioFocus_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RequestAudioFocus_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RequestAudioFocus_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/RequestAudioFocus_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__RequestAudioFocus_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMute_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__SetMute_Request__init(msg: *mut SetMute_Request) -> bool;
    fn aimdk_msgs__srv__SetMute_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetMute_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__SetMute_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetMute_Request>);
    fn aimdk_msgs__srv__SetMute_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetMute_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetMute_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__SetMute_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMute_Request {
    /// 请求头
    pub request: super::super::msg::rmw::CommonRequest,

    /// 请求静音状态
    /// true(mute)
    /// false(unmute)
    pub is_mute: bool,

}



impl Default for SetMute_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__SetMute_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__SetMute_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetMute_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMute_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMute_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMute_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetMute_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetMute_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/SetMute_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMute_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMute_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__SetMute_Response__init(msg: *mut SetMute_Response) -> bool;
    fn aimdk_msgs__srv__SetMute_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetMute_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__SetMute_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetMute_Response>);
    fn aimdk_msgs__srv__SetMute_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetMute_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetMute_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__SetMute_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMute_Response {
    /// ----------------------------------------------------
    /// response
    /// 响应头
    pub reponse: super::super::msg::rmw::CommonResponse,

    /// 当前静音状态
    pub is_mute: bool,

}



impl Default for SetMute_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__SetMute_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__SetMute_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetMute_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMute_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMute_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMute_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetMute_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetMute_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/SetMute_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMute_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetVolume_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__SetVolume_Request__init(msg: *mut SetVolume_Request) -> bool;
    fn aimdk_msgs__srv__SetVolume_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetVolume_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__SetVolume_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetVolume_Request>);
    fn aimdk_msgs__srv__SetVolume_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetVolume_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetVolume_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__SetVolume_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetVolume_Request {
    /// 请求头
    pub request: super::super::msg::rmw::CommonRequest,

    /// 请求音量（0~100）
    pub audio_volume: u32,

}



impl Default for SetVolume_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__SetVolume_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__SetVolume_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetVolume_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetVolume_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetVolume_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetVolume_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetVolume_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetVolume_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/SetVolume_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetVolume_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetVolume_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__SetVolume_Response__init(msg: *mut SetVolume_Response) -> bool;
    fn aimdk_msgs__srv__SetVolume_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetVolume_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__SetVolume_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetVolume_Response>);
    fn aimdk_msgs__srv__SetVolume_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetVolume_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetVolume_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__SetVolume_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetVolume_Response {
    /// ----------------------------------------------------
    /// response
    /// 响应头
    pub reponse: super::super::msg::rmw::CommonResponse,

    /// 播放音量（0~100）
    pub audio_volume: u32,

}



impl Default for SetVolume_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__SetVolume_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__SetVolume_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetVolume_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetVolume_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetVolume_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetVolume_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetVolume_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetVolume_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/SetVolume_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetVolume_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__StopAudioPlay_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__StopAudioPlay_Request__init(msg: *mut StopAudioPlay_Request) -> bool;
    fn aimdk_msgs__srv__StopAudioPlay_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<StopAudioPlay_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__StopAudioPlay_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<StopAudioPlay_Request>);
    fn aimdk_msgs__srv__StopAudioPlay_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<StopAudioPlay_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<StopAudioPlay_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__StopAudioPlay_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct StopAudioPlay_Request {
    /// 请求头
    pub request: super::super::msg::rmw::CommonRequest,

}



impl Default for StopAudioPlay_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__StopAudioPlay_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__StopAudioPlay_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for StopAudioPlay_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__StopAudioPlay_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__StopAudioPlay_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__StopAudioPlay_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for StopAudioPlay_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for StopAudioPlay_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/StopAudioPlay_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__StopAudioPlay_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__StopAudioPlay_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__StopAudioPlay_Response__init(msg: *mut StopAudioPlay_Response) -> bool;
    fn aimdk_msgs__srv__StopAudioPlay_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<StopAudioPlay_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__StopAudioPlay_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<StopAudioPlay_Response>);
    fn aimdk_msgs__srv__StopAudioPlay_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<StopAudioPlay_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<StopAudioPlay_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__StopAudioPlay_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct StopAudioPlay_Response {
    /// ----------------------------------------------------
    /// response
    /// 响应头
    pub reponse: super::super::msg::rmw::CommonResponse,

}



impl Default for StopAudioPlay_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__StopAudioPlay_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__StopAudioPlay_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for StopAudioPlay_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__StopAudioPlay_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__StopAudioPlay_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__StopAudioPlay_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for StopAudioPlay_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for StopAudioPlay_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/StopAudioPlay_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__StopAudioPlay_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetAllJointState_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetAllJointState_Request__init(msg: *mut GetAllJointState_Request) -> bool;
    fn aimdk_msgs__srv__GetAllJointState_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetAllJointState_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetAllJointState_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetAllJointState_Request>);
    fn aimdk_msgs__srv__GetAllJointState_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetAllJointState_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetAllJointState_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetAllJointState_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetAllJointState_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub request: super::super::msg::rmw::CommonRequest,

}



impl Default for GetAllJointState_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetAllJointState_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetAllJointState_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetAllJointState_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetAllJointState_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetAllJointState_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetAllJointState_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetAllJointState_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetAllJointState_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetAllJointState_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetAllJointState_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetAllJointState_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetAllJointState_Response__init(msg: *mut GetAllJointState_Response) -> bool;
    fn aimdk_msgs__srv__GetAllJointState_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetAllJointState_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetAllJointState_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetAllJointState_Response>);
    fn aimdk_msgs__srv__GetAllJointState_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetAllJointState_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetAllJointState_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetAllJointState_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetAllJointState_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub reponse: super::super::msg::rmw::CommonResponse,


    // This member is not documented.
    #[allow(missing_docs)]
    pub head_joints: rosidl_runtime_rs::Sequence<super::super::msg::rmw::JointState>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub arm_joints: rosidl_runtime_rs::Sequence<super::super::msg::rmw::JointState>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub waist_joints: rosidl_runtime_rs::Sequence<super::super::msg::rmw::JointState>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub leg_joints: rosidl_runtime_rs::Sequence<super::super::msg::rmw::JointState>,

}



impl Default for GetAllJointState_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetAllJointState_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetAllJointState_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetAllJointState_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetAllJointState_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetAllJointState_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetAllJointState_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetAllJointState_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetAllJointState_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetAllJointState_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetAllJointState_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetHandType_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetHandType_Request__init(msg: *mut GetHandType_Request) -> bool;
    fn aimdk_msgs__srv__GetHandType_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetHandType_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetHandType_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetHandType_Request>);
    fn aimdk_msgs__srv__GetHandType_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetHandType_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetHandType_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetHandType_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetHandType_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub request: super::super::msg::rmw::CommonRequest,

}



impl Default for GetHandType_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetHandType_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetHandType_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetHandType_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetHandType_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetHandType_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetHandType_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetHandType_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetHandType_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetHandType_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetHandType_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetHandType_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetHandType_Response__init(msg: *mut GetHandType_Response) -> bool;
    fn aimdk_msgs__srv__GetHandType_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetHandType_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetHandType_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetHandType_Response>);
    fn aimdk_msgs__srv__GetHandType_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetHandType_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetHandType_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetHandType_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetHandType_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub reponse: super::super::msg::rmw::CommonResponse,


    // This member is not documented.
    #[allow(missing_docs)]
    pub left_hands_type: super::super::msg::rmw::HandType,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right_hands_type: super::super::msg::rmw::HandType,

}



impl Default for GetHandType_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetHandType_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetHandType_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetHandType_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetHandType_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetHandType_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetHandType_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetHandType_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetHandType_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetHandType_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetHandType_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetPmuLed_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__SetPmuLed_Request__init(msg: *mut SetPmuLed_Request) -> bool;
    fn aimdk_msgs__srv__SetPmuLed_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetPmuLed_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__SetPmuLed_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetPmuLed_Request>);
    fn aimdk_msgs__srv__SetPmuLed_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetPmuLed_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetPmuLed_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__SetPmuLed_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetPmuLed_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub request: super::super::msg::rmw::CommonRequest,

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

    /// 优先级重置标志
    pub reset_priority: bool,

}

impl SetPmuLed_Request {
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


impl Default for SetPmuLed_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__SetPmuLed_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__SetPmuLed_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetPmuLed_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetPmuLed_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetPmuLed_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetPmuLed_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetPmuLed_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetPmuLed_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/SetPmuLed_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetPmuLed_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetPmuLed_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__SetPmuLed_Response__init(msg: *mut SetPmuLed_Response) -> bool;
    fn aimdk_msgs__srv__SetPmuLed_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetPmuLed_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__SetPmuLed_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetPmuLed_Response>);
    fn aimdk_msgs__srv__SetPmuLed_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetPmuLed_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetPmuLed_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__SetPmuLed_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetPmuLed_Response {
    /// 响应头
    pub header: super::super::msg::rmw::ResponseHeader,

    /// 设置是否成功
    pub status_code: u16,

}



impl Default for SetPmuLed_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__SetPmuLed_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__SetPmuLed_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetPmuLed_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetPmuLed_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetPmuLed_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetPmuLed_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetPmuLed_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetPmuLed_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/SetPmuLed_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetPmuLed_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetHdsEventHistory_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetHdsEventHistory_Request__init(msg: *mut GetHdsEventHistory_Request) -> bool;
    fn aimdk_msgs__srv__GetHdsEventHistory_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetHdsEventHistory_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetHdsEventHistory_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetHdsEventHistory_Request>);
    fn aimdk_msgs__srv__GetHdsEventHistory_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetHdsEventHistory_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetHdsEventHistory_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetHdsEventHistory_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetHdsEventHistory_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::RequestHeader,

    /// 过滤条件
    pub query: super::super::msg::rmw::HdsEventQuery,

}



impl Default for GetHdsEventHistory_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetHdsEventHistory_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetHdsEventHistory_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetHdsEventHistory_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetHdsEventHistory_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetHdsEventHistory_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetHdsEventHistory_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetHdsEventHistory_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetHdsEventHistory_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetHdsEventHistory_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetHdsEventHistory_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetHdsEventHistory_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetHdsEventHistory_Response__init(msg: *mut GetHdsEventHistory_Response) -> bool;
    fn aimdk_msgs__srv__GetHdsEventHistory_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetHdsEventHistory_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetHdsEventHistory_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetHdsEventHistory_Response>);
    fn aimdk_msgs__srv__GetHdsEventHistory_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetHdsEventHistory_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetHdsEventHistory_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetHdsEventHistory_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetHdsEventHistory_Response {
    /// 响应头
    pub header: super::super::msg::rmw::ResponseHeader,

    /// 历史事件记录
    pub records: rosidl_runtime_rs::Sequence<super::super::msg::rmw::HdsEventRecord>,

    /// 满足过滤条件的总记录数
    pub total_count: u32,

    /// 是否还有更多数据
    pub has_more: bool,

}



impl Default for GetHdsEventHistory_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetHdsEventHistory_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetHdsEventHistory_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetHdsEventHistory_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetHdsEventHistory_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetHdsEventHistory_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetHdsEventHistory_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetHdsEventHistory_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetHdsEventHistory_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetHdsEventHistory_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetHdsEventHistory_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMicSourceRequest_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetMicSourceRequest_Request__init(msg: *mut GetMicSourceRequest_Request) -> bool;
    fn aimdk_msgs__srv__GetMicSourceRequest_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMicSourceRequest_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetMicSourceRequest_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMicSourceRequest_Request>);
    fn aimdk_msgs__srv__GetMicSourceRequest_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMicSourceRequest_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMicSourceRequest_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetMicSourceRequest_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMicSourceRequest_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::CommonRequest,

}



impl Default for GetMicSourceRequest_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetMicSourceRequest_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetMicSourceRequest_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMicSourceRequest_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMicSourceRequest_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMicSourceRequest_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMicSourceRequest_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMicSourceRequest_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMicSourceRequest_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetMicSourceRequest_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMicSourceRequest_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMicSourceRequest_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetMicSourceRequest_Response__init(msg: *mut GetMicSourceRequest_Response) -> bool;
    fn aimdk_msgs__srv__GetMicSourceRequest_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMicSourceRequest_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetMicSourceRequest_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMicSourceRequest_Response>);
    fn aimdk_msgs__srv__GetMicSourceRequest_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMicSourceRequest_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMicSourceRequest_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetMicSourceRequest_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMicSourceRequest_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::CommonResponse,


    // This member is not documented.
    #[allow(missing_docs)]
    pub mic_source: u32,

}



impl Default for GetMicSourceRequest_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetMicSourceRequest_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetMicSourceRequest_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMicSourceRequest_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMicSourceRequest_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMicSourceRequest_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMicSourceRequest_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMicSourceRequest_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMicSourceRequest_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetMicSourceRequest_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMicSourceRequest_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayTts_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__PlayTts_Request__init(msg: *mut PlayTts_Request) -> bool;
    fn aimdk_msgs__srv__PlayTts_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayTts_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__PlayTts_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayTts_Request>);
    fn aimdk_msgs__srv__PlayTts_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayTts_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayTts_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__PlayTts_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayTts_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::CommonRequest,


    // This member is not documented.
    #[allow(missing_docs)]
    pub tts_req: super::super::msg::rmw::PlayTtsRequest,

}



impl Default for PlayTts_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__PlayTts_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__PlayTts_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayTts_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayTts_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayTts_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayTts_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayTts_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayTts_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/PlayTts_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayTts_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayTts_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__PlayTts_Response__init(msg: *mut PlayTts_Response) -> bool;
    fn aimdk_msgs__srv__PlayTts_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayTts_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__PlayTts_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayTts_Response>);
    fn aimdk_msgs__srv__PlayTts_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayTts_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayTts_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__PlayTts_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayTts_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::CommonResponse,


    // This member is not documented.
    #[allow(missing_docs)]
    pub tts_resp: super::super::msg::rmw::PlayTtsResponse,

}



impl Default for PlayTts_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__PlayTts_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__PlayTts_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayTts_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayTts_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayTts_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__PlayTts_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayTts_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayTts_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/PlayTts_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__PlayTts_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetAgentPropertiesRequest_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__SetAgentPropertiesRequest_Request__init(msg: *mut SetAgentPropertiesRequest_Request) -> bool;
    fn aimdk_msgs__srv__SetAgentPropertiesRequest_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetAgentPropertiesRequest_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__SetAgentPropertiesRequest_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetAgentPropertiesRequest_Request>);
    fn aimdk_msgs__srv__SetAgentPropertiesRequest_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetAgentPropertiesRequest_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetAgentPropertiesRequest_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__SetAgentPropertiesRequest_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetAgentPropertiesRequest_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::CommonRequest,


    // This member is not documented.
    #[allow(missing_docs)]
    pub contents: super::super::msg::rmw::AgentProperties,

}



impl Default for SetAgentPropertiesRequest_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__SetAgentPropertiesRequest_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__SetAgentPropertiesRequest_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetAgentPropertiesRequest_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetAgentPropertiesRequest_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetAgentPropertiesRequest_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetAgentPropertiesRequest_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetAgentPropertiesRequest_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetAgentPropertiesRequest_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/SetAgentPropertiesRequest_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetAgentPropertiesRequest_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetAgentPropertiesRequest_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__SetAgentPropertiesRequest_Response__init(msg: *mut SetAgentPropertiesRequest_Response) -> bool;
    fn aimdk_msgs__srv__SetAgentPropertiesRequest_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetAgentPropertiesRequest_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__SetAgentPropertiesRequest_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetAgentPropertiesRequest_Response>);
    fn aimdk_msgs__srv__SetAgentPropertiesRequest_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetAgentPropertiesRequest_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetAgentPropertiesRequest_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__SetAgentPropertiesRequest_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetAgentPropertiesRequest_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::CommonResponse,

}



impl Default for SetAgentPropertiesRequest_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__SetAgentPropertiesRequest_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__SetAgentPropertiesRequest_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetAgentPropertiesRequest_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetAgentPropertiesRequest_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetAgentPropertiesRequest_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetAgentPropertiesRequest_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetAgentPropertiesRequest_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetAgentPropertiesRequest_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/SetAgentPropertiesRequest_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetAgentPropertiesRequest_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMicSourceRequest_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__SetMicSourceRequest_Request__init(msg: *mut SetMicSourceRequest_Request) -> bool;
    fn aimdk_msgs__srv__SetMicSourceRequest_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetMicSourceRequest_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__SetMicSourceRequest_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetMicSourceRequest_Request>);
    fn aimdk_msgs__srv__SetMicSourceRequest_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetMicSourceRequest_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetMicSourceRequest_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__SetMicSourceRequest_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMicSourceRequest_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::CommonRequest,


    // This member is not documented.
    #[allow(missing_docs)]
    pub mic_source: u32,

}



impl Default for SetMicSourceRequest_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__SetMicSourceRequest_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__SetMicSourceRequest_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetMicSourceRequest_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMicSourceRequest_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMicSourceRequest_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMicSourceRequest_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetMicSourceRequest_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetMicSourceRequest_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/SetMicSourceRequest_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMicSourceRequest_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMicSourceRequest_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__SetMicSourceRequest_Response__init(msg: *mut SetMicSourceRequest_Response) -> bool;
    fn aimdk_msgs__srv__SetMicSourceRequest_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetMicSourceRequest_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__SetMicSourceRequest_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetMicSourceRequest_Response>);
    fn aimdk_msgs__srv__SetMicSourceRequest_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetMicSourceRequest_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetMicSourceRequest_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__SetMicSourceRequest_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMicSourceRequest_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::CommonResponse,

}



impl Default for SetMicSourceRequest_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__SetMicSourceRequest_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__SetMicSourceRequest_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetMicSourceRequest_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMicSourceRequest_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMicSourceRequest_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMicSourceRequest_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetMicSourceRequest_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetMicSourceRequest_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/SetMicSourceRequest_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMicSourceRequest_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMcAction_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetMcAction_Request__init(msg: *mut GetMcAction_Request) -> bool;
    fn aimdk_msgs__srv__GetMcAction_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMcAction_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetMcAction_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMcAction_Request>);
    fn aimdk_msgs__srv__GetMcAction_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMcAction_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMcAction_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetMcAction_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMcAction_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub request: super::super::msg::rmw::CommonRequest,

}



impl Default for GetMcAction_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetMcAction_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetMcAction_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMcAction_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcAction_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcAction_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcAction_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMcAction_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMcAction_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetMcAction_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMcAction_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMcAction_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetMcAction_Response__init(msg: *mut GetMcAction_Response) -> bool;
    fn aimdk_msgs__srv__GetMcAction_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMcAction_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetMcAction_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMcAction_Response>);
    fn aimdk_msgs__srv__GetMcAction_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMcAction_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMcAction_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetMcAction_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMcAction_Response {
    /// 响应头
    pub header: super::super::msg::rmw::ResponseHeader,

    /// Action信息
    pub info: super::super::msg::rmw::McActionInfo,

}



impl Default for GetMcAction_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetMcAction_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetMcAction_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMcAction_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcAction_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcAction_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcAction_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMcAction_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMcAction_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetMcAction_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMcAction_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMcAction_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__SetMcAction_Request__init(msg: *mut SetMcAction_Request) -> bool;
    fn aimdk_msgs__srv__SetMcAction_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetMcAction_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__SetMcAction_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetMcAction_Request>);
    fn aimdk_msgs__srv__SetMcAction_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetMcAction_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetMcAction_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__SetMcAction_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMcAction_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::RequestHeader,

    /// 输入源
    pub source: rosidl_runtime_rs::String,

    /// Action命令
    pub command: super::super::msg::rmw::McActionCommand,

}



impl Default for SetMcAction_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__SetMcAction_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__SetMcAction_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetMcAction_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcAction_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcAction_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcAction_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetMcAction_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetMcAction_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/SetMcAction_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMcAction_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMcAction_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__SetMcAction_Response__init(msg: *mut SetMcAction_Response) -> bool;
    fn aimdk_msgs__srv__SetMcAction_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetMcAction_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__SetMcAction_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetMcAction_Response>);
    fn aimdk_msgs__srv__SetMcAction_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetMcAction_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetMcAction_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__SetMcAction_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMcAction_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub response: super::super::msg::rmw::CommonResponse,

}



impl Default for SetMcAction_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__SetMcAction_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__SetMcAction_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetMcAction_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcAction_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcAction_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcAction_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetMcAction_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetMcAction_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/SetMcAction_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMcAction_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetCurrentInputSource_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetCurrentInputSource_Request__init(msg: *mut GetCurrentInputSource_Request) -> bool;
    fn aimdk_msgs__srv__GetCurrentInputSource_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentInputSource_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetCurrentInputSource_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentInputSource_Request>);
    fn aimdk_msgs__srv__GetCurrentInputSource_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetCurrentInputSource_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetCurrentInputSource_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetCurrentInputSource_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentInputSource_Request {
    /// Request 部分
    pub request: super::super::msg::rmw::CommonRequest,

}



impl Default for GetCurrentInputSource_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetCurrentInputSource_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetCurrentInputSource_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetCurrentInputSource_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetCurrentInputSource_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetCurrentInputSource_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetCurrentInputSource_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetCurrentInputSource_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetCurrentInputSource_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetCurrentInputSource_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetCurrentInputSource_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetCurrentInputSource_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetCurrentInputSource_Response__init(msg: *mut GetCurrentInputSource_Response) -> bool;
    fn aimdk_msgs__srv__GetCurrentInputSource_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentInputSource_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetCurrentInputSource_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentInputSource_Response>);
    fn aimdk_msgs__srv__GetCurrentInputSource_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetCurrentInputSource_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetCurrentInputSource_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetCurrentInputSource_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentInputSource_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub response: super::super::msg::rmw::CommonTaskResponse,


    // This member is not documented.
    #[allow(missing_docs)]
    pub input_source: super::super::msg::rmw::McInputSource,

}



impl Default for GetCurrentInputSource_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetCurrentInputSource_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetCurrentInputSource_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetCurrentInputSource_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetCurrentInputSource_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetCurrentInputSource_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetCurrentInputSource_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetCurrentInputSource_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetCurrentInputSource_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetCurrentInputSource_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetCurrentInputSource_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Request__init(msg: *mut GetMcLocomotionSpeedStatus_Request) -> bool;
    fn aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMcLocomotionSpeedStatus_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMcLocomotionSpeedStatus_Request>);
    fn aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMcLocomotionSpeedStatus_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMcLocomotionSpeedStatus_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMcLocomotionSpeedStatus_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub request: super::super::msg::rmw::CommonRequest,

}



impl Default for GetMcLocomotionSpeedStatus_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMcLocomotionSpeedStatus_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMcLocomotionSpeedStatus_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMcLocomotionSpeedStatus_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetMcLocomotionSpeedStatus_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Response__init(msg: *mut GetMcLocomotionSpeedStatus_Response) -> bool;
    fn aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMcLocomotionSpeedStatus_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMcLocomotionSpeedStatus_Response>);
    fn aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMcLocomotionSpeedStatus_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMcLocomotionSpeedStatus_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMcLocomotionSpeedStatus_Response {
    /// 响应头
    pub header: super::super::msg::rmw::ResponseHeader,

    /// current speed mode and speed bounds
    pub current_speed_status: super::super::msg::rmw::McLocomotionSpeedStatus,

    /// none
    pub none_speed_status: super::super::msg::rmw::McLocomotionSpeedStatus,

    /// low
    pub low_speed_status: super::super::msg::rmw::McLocomotionSpeedStatus,

    /// medium
    pub medium_speed_status: super::super::msg::rmw::McLocomotionSpeedStatus,

    /// high
    pub high_speed_status: super::super::msg::rmw::McLocomotionSpeedStatus,

    /// locomotion_step
    pub step_speed_status: super::super::msg::rmw::McLocomotionSpeedStatus,

}



impl Default for GetMcLocomotionSpeedStatus_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMcLocomotionSpeedStatus_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMcLocomotionSpeedStatus_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMcLocomotionSpeedStatus_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetMcLocomotionSpeedStatus_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMcPresetMotionState_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetMcPresetMotionState_Request__init(msg: *mut GetMcPresetMotionState_Request) -> bool;
    fn aimdk_msgs__srv__GetMcPresetMotionState_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMcPresetMotionState_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetMcPresetMotionState_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMcPresetMotionState_Request>);
    fn aimdk_msgs__srv__GetMcPresetMotionState_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMcPresetMotionState_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMcPresetMotionState_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetMcPresetMotionState_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMcPresetMotionState_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub request: super::super::msg::rmw::CommonTaskRequest,

}



impl Default for GetMcPresetMotionState_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetMcPresetMotionState_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetMcPresetMotionState_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMcPresetMotionState_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcPresetMotionState_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcPresetMotionState_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcPresetMotionState_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMcPresetMotionState_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMcPresetMotionState_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetMcPresetMotionState_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMcPresetMotionState_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMcPresetMotionState_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetMcPresetMotionState_Response__init(msg: *mut GetMcPresetMotionState_Response) -> bool;
    fn aimdk_msgs__srv__GetMcPresetMotionState_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMcPresetMotionState_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetMcPresetMotionState_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMcPresetMotionState_Response>);
    fn aimdk_msgs__srv__GetMcPresetMotionState_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMcPresetMotionState_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMcPresetMotionState_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetMcPresetMotionState_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMcPresetMotionState_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub response: super::super::msg::rmw::CommonTaskResponse,

}



impl Default for GetMcPresetMotionState_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetMcPresetMotionState_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetMcPresetMotionState_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMcPresetMotionState_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcPresetMotionState_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcPresetMotionState_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetMcPresetMotionState_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMcPresetMotionState_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMcPresetMotionState_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetMcPresetMotionState_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetMcPresetMotionState_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMcInputSource_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__SetMcInputSource_Request__init(msg: *mut SetMcInputSource_Request) -> bool;
    fn aimdk_msgs__srv__SetMcInputSource_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetMcInputSource_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__SetMcInputSource_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetMcInputSource_Request>);
    fn aimdk_msgs__srv__SetMcInputSource_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetMcInputSource_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetMcInputSource_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__SetMcInputSource_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMcInputSource_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub request: super::super::msg::rmw::CommonRequest,

    /// ADD MODIFY DELETE DISABLE ENABLE
    pub action: super::super::msg::rmw::McInputAction,


    // This member is not documented.
    #[allow(missing_docs)]
    pub input_source: super::super::msg::rmw::McInputSource,

}



impl Default for SetMcInputSource_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__SetMcInputSource_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__SetMcInputSource_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetMcInputSource_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcInputSource_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcInputSource_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcInputSource_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetMcInputSource_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetMcInputSource_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/SetMcInputSource_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMcInputSource_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMcInputSource_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__SetMcInputSource_Response__init(msg: *mut SetMcInputSource_Response) -> bool;
    fn aimdk_msgs__srv__SetMcInputSource_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetMcInputSource_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__SetMcInputSource_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetMcInputSource_Response>);
    fn aimdk_msgs__srv__SetMcInputSource_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetMcInputSource_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetMcInputSource_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__SetMcInputSource_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMcInputSource_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub response: super::super::msg::rmw::CommonTaskResponse,

}



impl Default for SetMcInputSource_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__SetMcInputSource_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__SetMcInputSource_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetMcInputSource_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcInputSource_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcInputSource_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcInputSource_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetMcInputSource_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetMcInputSource_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/SetMcInputSource_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMcInputSource_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMcPresetMotion_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__SetMcPresetMotion_Request__init(msg: *mut SetMcPresetMotion_Request) -> bool;
    fn aimdk_msgs__srv__SetMcPresetMotion_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetMcPresetMotion_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__SetMcPresetMotion_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetMcPresetMotion_Request>);
    fn aimdk_msgs__srv__SetMcPresetMotion_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetMcPresetMotion_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetMcPresetMotion_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__SetMcPresetMotion_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMcPresetMotion_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::super::msg::rmw::RequestHeader,

    /// 输入源
    pub input_source: super::super::msg::rmw::McInputSource,

    /// 控制区域
    pub area: super::super::msg::rmw::McControlArea,

    /// 预设动作
    pub motion: super::super::msg::rmw::McPresetMotion,

    /// 是否打断前一个动作
    pub interrupt: bool,

    /// 自定义动作地址
    pub ani_path: rosidl_runtime_rs::String,

    /// 动作运行时间，0代表立刻运行，单位: ms (UNIX时间)
    pub play_timestamp: u64,

}



impl Default for SetMcPresetMotion_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__SetMcPresetMotion_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__SetMcPresetMotion_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetMcPresetMotion_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcPresetMotion_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcPresetMotion_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcPresetMotion_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetMcPresetMotion_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetMcPresetMotion_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/SetMcPresetMotion_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMcPresetMotion_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMcPresetMotion_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__SetMcPresetMotion_Response__init(msg: *mut SetMcPresetMotion_Response) -> bool;
    fn aimdk_msgs__srv__SetMcPresetMotion_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetMcPresetMotion_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__SetMcPresetMotion_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetMcPresetMotion_Response>);
    fn aimdk_msgs__srv__SetMcPresetMotion_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetMcPresetMotion_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetMcPresetMotion_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__SetMcPresetMotion_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMcPresetMotion_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub response: super::super::msg::rmw::CommonTaskResponse,

}



impl Default for SetMcPresetMotion_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__SetMcPresetMotion_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__SetMcPresetMotion_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetMcPresetMotion_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcPresetMotion_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcPresetMotion_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__SetMcPresetMotion_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetMcPresetMotion_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetMcPresetMotion_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/SetMcPresetMotion_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__SetMcPresetMotion_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetStoredMapByName_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetStoredMapByName_Request__init(msg: *mut GetStoredMapByName_Request) -> bool;
    fn aimdk_msgs__srv__GetStoredMapByName_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetStoredMapByName_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetStoredMapByName_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetStoredMapByName_Request>);
    fn aimdk_msgs__srv__GetStoredMapByName_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetStoredMapByName_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetStoredMapByName_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetStoredMapByName_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetStoredMapByName_Request {
    /// 请求数据头
    pub header: std_msgs::msg::rmw::Header,

    /// -------------------------------------------------------------
    /// 地图名称
    pub map_name: rosidl_runtime_rs::String,

}



impl Default for GetStoredMapByName_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetStoredMapByName_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetStoredMapByName_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetStoredMapByName_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetStoredMapByName_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetStoredMapByName_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetStoredMapByName_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetStoredMapByName_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetStoredMapByName_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetStoredMapByName_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetStoredMapByName_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetStoredMapByName_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetStoredMapByName_Response__init(msg: *mut GetStoredMapByName_Response) -> bool;
    fn aimdk_msgs__srv__GetStoredMapByName_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetStoredMapByName_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetStoredMapByName_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetStoredMapByName_Response>);
    fn aimdk_msgs__srv__GetStoredMapByName_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetStoredMapByName_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetStoredMapByName_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetStoredMapByName_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetStoredMapByName_Response {
    /// 接口返回码, 0代表成功，其他错误码有各自含义
    pub code: u64,

    /// -------------------------------------------------------------
    /// 响应数据头
    pub header: std_msgs::msg::rmw::Header,

    /// -------------------------------------------------------------
    /// 地图信息, 包含了长宽，分辨率等信息
    pub map_info: nav_msgs::msg::rmw::MapMetaData,

    /// -------------------------------------------------------------
    /// 拓扑信息
    /// 相应地图的版本号
    pub map_version: u64,

    /// -------------------------------------------------------------
    /// 地图路径, 地图保存的png路径
    pub map_path: rosidl_runtime_rs::String,

    /// -------------------------------------------------------------
    /// 地图数据 单通道数据，三个值-1，100，0 (此字段暂时因T2跨板通信保留)
    pub data: rosidl_runtime_rs::Sequence<i8>,

    /// -------------------------------------------------------------
    /// 导航点拓扑信息，二维位姿，已变换到世界坐标系下
    pub navi_points: rosidl_runtime_rs::Sequence<super::super::msg::rmw::NaviPoint>,

    /// -------------------------------------------------------------
    /// 二维码点拓扑信息
    pub qr_points: rosidl_runtime_rs::Sequence<super::super::msg::rmw::QRPoint>,

    /// -------------------------------------------------------------
    /// 高精度点拓扑信息
    pub hr_points: rosidl_runtime_rs::Sequence<super::super::msg::rmw::HRPoint>,

    /// -------------------------------------------------------------
    /// 路径拓扑信息
    pub paths: rosidl_runtime_rs::Sequence<super::super::msg::rmw::Path>,

    /// -------------------------------------------------------------
    /// 拓扑信息
    /// 区域拓扑信息，当前仅包含虚拟墙信息
    pub regions: rosidl_runtime_rs::Sequence<super::super::msg::rmw::Region>,

    /// -------------------------------------------------------------
    /// 地图ID
    pub map_id: u64,

}



impl Default for GetStoredMapByName_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetStoredMapByName_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetStoredMapByName_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetStoredMapByName_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetStoredMapByName_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetStoredMapByName_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetStoredMapByName_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetStoredMapByName_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetStoredMapByName_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetStoredMapByName_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetStoredMapByName_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetSystemState_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetSystemState_Request__init(msg: *mut GetSystemState_Request) -> bool;
    fn aimdk_msgs__srv__GetSystemState_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetSystemState_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetSystemState_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetSystemState_Request>);
    fn aimdk_msgs__srv__GetSystemState_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetSystemState_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetSystemState_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetSystemState_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetSystemState_Request {
    /// --------------------------------------------------------------------------------------------------------------
    /// 获取系统状态
    /// --------------------------------------------------------------------------------------------------------------
    /// ----------------------------------------------------
    /// 请求头
    pub header: super::super::msg::rmw::CommonRequest,

}



impl Default for GetSystemState_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetSystemState_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetSystemState_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetSystemState_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetSystemState_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetSystemState_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetSystemState_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetSystemState_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetSystemState_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetSystemState_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetSystemState_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetSystemState_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__GetSystemState_Response__init(msg: *mut GetSystemState_Response) -> bool;
    fn aimdk_msgs__srv__GetSystemState_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetSystemState_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__GetSystemState_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetSystemState_Response>);
    fn aimdk_msgs__srv__GetSystemState_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetSystemState_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetSystemState_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__GetSystemState_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetSystemState_Response {
    /// ---------------------------------------------------- resp
    /// 响应头
    pub header: super::super::msg::rmw::CommonResponse,

    /// -----------------------------------------------------
    /// 当前系统状态名
    pub cur_state: rosidl_runtime_rs::String,

    /// ----------------------------------------------------
    /// 系统当前情况
    pub curr_status: super::super::msg::rmw::SystemStatus,

}



impl Default for GetSystemState_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__GetSystemState_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__GetSystemState_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetSystemState_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetSystemState_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetSystemState_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__GetSystemState_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetSystemState_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetSystemState_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/GetSystemState_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__GetSystemState_Response() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__MigrateSystemState_Request() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__MigrateSystemState_Request__init(msg: *mut MigrateSystemState_Request) -> bool;
    fn aimdk_msgs__srv__MigrateSystemState_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<MigrateSystemState_Request>, size: usize) -> bool;
    fn aimdk_msgs__srv__MigrateSystemState_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<MigrateSystemState_Request>);
    fn aimdk_msgs__srv__MigrateSystemState_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<MigrateSystemState_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<MigrateSystemState_Request>) -> bool;
}

// Corresponds to aimdk_msgs__srv__MigrateSystemState_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MigrateSystemState_Request {
    /// --------------------------------------------------------------------------------------------------------------
    /// 设置系统状态
    /// --------------------------------------------------------------------------------------------------------------
    /// ----------------------------------------------------
    /// 请求头
    pub header: super::super::msg::rmw::CommonRequest,

    /// ----------------------------------------------------
    ///  请求切换的系统状态
    pub state: rosidl_runtime_rs::String,

}



impl Default for MigrateSystemState_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__MigrateSystemState_Request__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__MigrateSystemState_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for MigrateSystemState_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__MigrateSystemState_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__MigrateSystemState_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__MigrateSystemState_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for MigrateSystemState_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for MigrateSystemState_Request where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/MigrateSystemState_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__MigrateSystemState_Request() }
  }
}


#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__MigrateSystemState_Response() -> *const std::ffi::c_void;
}

#[link(name = "aimdk_msgs__rosidl_generator_c")]
extern "C" {
    fn aimdk_msgs__srv__MigrateSystemState_Response__init(msg: *mut MigrateSystemState_Response) -> bool;
    fn aimdk_msgs__srv__MigrateSystemState_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<MigrateSystemState_Response>, size: usize) -> bool;
    fn aimdk_msgs__srv__MigrateSystemState_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<MigrateSystemState_Response>);
    fn aimdk_msgs__srv__MigrateSystemState_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<MigrateSystemState_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<MigrateSystemState_Response>) -> bool;
}

// Corresponds to aimdk_msgs__srv__MigrateSystemState_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MigrateSystemState_Response {
    /// ---------------------------------------------------- resp
    /// 响应头
    pub header: super::super::msg::rmw::CommonResponse,

}



impl Default for MigrateSystemState_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !aimdk_msgs__srv__MigrateSystemState_Response__init(&mut msg as *mut _) {
        panic!("Call to aimdk_msgs__srv__MigrateSystemState_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for MigrateSystemState_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__MigrateSystemState_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__MigrateSystemState_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { aimdk_msgs__srv__MigrateSystemState_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for MigrateSystemState_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for MigrateSystemState_Response where Self: Sized {
  const TYPE_NAME: &'static str = "aimdk_msgs/srv/MigrateSystemState_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__aimdk_msgs__srv__MigrateSystemState_Response() }
  }
}






#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__ExecuteActionResource() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__ExecuteActionResource
#[allow(missing_docs, non_camel_case_types)]
pub struct ExecuteActionResource;

impl rosidl_runtime_rs::Service for ExecuteActionResource {
    type Request = ExecuteActionResource_Request;
    type Response = ExecuteActionResource_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__ExecuteActionResource() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetRobotResources() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__GetRobotResources
#[allow(missing_docs, non_camel_case_types)]
pub struct GetRobotResources;

impl rosidl_runtime_rs::Service for GetRobotResources {
    type Request = GetRobotResources_Request;
    type Response = GetRobotResources_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetRobotResources() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GroupControlTimeSync() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__GroupControlTimeSync
#[allow(missing_docs, non_camel_case_types)]
pub struct GroupControlTimeSync;

impl rosidl_runtime_rs::Service for GroupControlTimeSync {
    type Request = GroupControlTimeSync_Request;
    type Response = GroupControlTimeSync_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GroupControlTimeSync() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__PlayEmoji() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__PlayEmoji
#[allow(missing_docs, non_camel_case_types)]
pub struct PlayEmoji;

impl rosidl_runtime_rs::Service for PlayEmoji {
    type Request = PlayEmoji_Request;
    type Response = PlayEmoji_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__PlayEmoji() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__PlayEmojiGroup() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__PlayEmojiGroup
#[allow(missing_docs, non_camel_case_types)]
pub struct PlayEmojiGroup;

impl rosidl_runtime_rs::Service for PlayEmojiGroup {
    type Request = PlayEmojiGroup_Request;
    type Response = PlayEmojiGroup_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__PlayEmojiGroup() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__PlayVideo() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__PlayVideo
#[allow(missing_docs, non_camel_case_types)]
pub struct PlayVideo;

impl rosidl_runtime_rs::Service for PlayVideo {
    type Request = PlayVideo_Request;
    type Response = PlayVideo_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__PlayVideo() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__PlayVideoGroup() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__PlayVideoGroup
#[allow(missing_docs, non_camel_case_types)]
pub struct PlayVideoGroup;

impl rosidl_runtime_rs::Service for PlayVideoGroup {
    type Request = PlayVideoGroup_Request;
    type Response = PlayVideoGroup_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__PlayVideoGroup() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__AbandonAudioFocus() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__AbandonAudioFocus
#[allow(missing_docs, non_camel_case_types)]
pub struct AbandonAudioFocus;

impl rosidl_runtime_rs::Service for AbandonAudioFocus {
    type Request = AbandonAudioFocus_Request;
    type Response = AbandonAudioFocus_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__AbandonAudioFocus() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetMute() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__GetMute
#[allow(missing_docs, non_camel_case_types)]
pub struct GetMute;

impl rosidl_runtime_rs::Service for GetMute {
    type Request = GetMute_Request;
    type Response = GetMute_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetMute() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetVolume() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__GetVolume
#[allow(missing_docs, non_camel_case_types)]
pub struct GetVolume;

impl rosidl_runtime_rs::Service for GetVolume {
    type Request = GetVolume_Request;
    type Response = GetVolume_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetVolume() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__PlayAudioFile() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__PlayAudioFile
#[allow(missing_docs, non_camel_case_types)]
pub struct PlayAudioFile;

impl rosidl_runtime_rs::Service for PlayAudioFile {
    type Request = PlayAudioFile_Request;
    type Response = PlayAudioFile_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__PlayAudioFile() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__RequestAudioFocus() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__RequestAudioFocus
#[allow(missing_docs, non_camel_case_types)]
pub struct RequestAudioFocus;

impl rosidl_runtime_rs::Service for RequestAudioFocus {
    type Request = RequestAudioFocus_Request;
    type Response = RequestAudioFocus_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__RequestAudioFocus() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__SetMute() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__SetMute
#[allow(missing_docs, non_camel_case_types)]
pub struct SetMute;

impl rosidl_runtime_rs::Service for SetMute {
    type Request = SetMute_Request;
    type Response = SetMute_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__SetMute() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__SetVolume() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__SetVolume
#[allow(missing_docs, non_camel_case_types)]
pub struct SetVolume;

impl rosidl_runtime_rs::Service for SetVolume {
    type Request = SetVolume_Request;
    type Response = SetVolume_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__SetVolume() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__StopAudioPlay() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__StopAudioPlay
#[allow(missing_docs, non_camel_case_types)]
pub struct StopAudioPlay;

impl rosidl_runtime_rs::Service for StopAudioPlay {
    type Request = StopAudioPlay_Request;
    type Response = StopAudioPlay_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__StopAudioPlay() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetAllJointState() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__GetAllJointState
#[allow(missing_docs, non_camel_case_types)]
pub struct GetAllJointState;

impl rosidl_runtime_rs::Service for GetAllJointState {
    type Request = GetAllJointState_Request;
    type Response = GetAllJointState_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetAllJointState() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetHandType() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__GetHandType
#[allow(missing_docs, non_camel_case_types)]
pub struct GetHandType;

impl rosidl_runtime_rs::Service for GetHandType {
    type Request = GetHandType_Request;
    type Response = GetHandType_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetHandType() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__SetPmuLed() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__SetPmuLed
#[allow(missing_docs, non_camel_case_types)]
pub struct SetPmuLed;

impl rosidl_runtime_rs::Service for SetPmuLed {
    type Request = SetPmuLed_Request;
    type Response = SetPmuLed_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__SetPmuLed() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetHdsEventHistory() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__GetHdsEventHistory
#[allow(missing_docs, non_camel_case_types)]
pub struct GetHdsEventHistory;

impl rosidl_runtime_rs::Service for GetHdsEventHistory {
    type Request = GetHdsEventHistory_Request;
    type Response = GetHdsEventHistory_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetHdsEventHistory() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetMicSourceRequest() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__GetMicSourceRequest
#[allow(missing_docs, non_camel_case_types)]
pub struct GetMicSourceRequest;

impl rosidl_runtime_rs::Service for GetMicSourceRequest {
    type Request = GetMicSourceRequest_Request;
    type Response = GetMicSourceRequest_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetMicSourceRequest() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__PlayTts() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__PlayTts
#[allow(missing_docs, non_camel_case_types)]
pub struct PlayTts;

impl rosidl_runtime_rs::Service for PlayTts {
    type Request = PlayTts_Request;
    type Response = PlayTts_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__PlayTts() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__SetAgentPropertiesRequest() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__SetAgentPropertiesRequest
#[allow(missing_docs, non_camel_case_types)]
pub struct SetAgentPropertiesRequest;

impl rosidl_runtime_rs::Service for SetAgentPropertiesRequest {
    type Request = SetAgentPropertiesRequest_Request;
    type Response = SetAgentPropertiesRequest_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__SetAgentPropertiesRequest() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__SetMicSourceRequest() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__SetMicSourceRequest
#[allow(missing_docs, non_camel_case_types)]
pub struct SetMicSourceRequest;

impl rosidl_runtime_rs::Service for SetMicSourceRequest {
    type Request = SetMicSourceRequest_Request;
    type Response = SetMicSourceRequest_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__SetMicSourceRequest() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetMcAction() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__GetMcAction
#[allow(missing_docs, non_camel_case_types)]
pub struct GetMcAction;

impl rosidl_runtime_rs::Service for GetMcAction {
    type Request = GetMcAction_Request;
    type Response = GetMcAction_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetMcAction() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__SetMcAction() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__SetMcAction
#[allow(missing_docs, non_camel_case_types)]
pub struct SetMcAction;

impl rosidl_runtime_rs::Service for SetMcAction {
    type Request = SetMcAction_Request;
    type Response = SetMcAction_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__SetMcAction() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetCurrentInputSource() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__GetCurrentInputSource
#[allow(missing_docs, non_camel_case_types)]
pub struct GetCurrentInputSource;

impl rosidl_runtime_rs::Service for GetCurrentInputSource {
    type Request = GetCurrentInputSource_Request;
    type Response = GetCurrentInputSource_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetCurrentInputSource() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetMcLocomotionSpeedStatus() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__GetMcLocomotionSpeedStatus
#[allow(missing_docs, non_camel_case_types)]
pub struct GetMcLocomotionSpeedStatus;

impl rosidl_runtime_rs::Service for GetMcLocomotionSpeedStatus {
    type Request = GetMcLocomotionSpeedStatus_Request;
    type Response = GetMcLocomotionSpeedStatus_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetMcLocomotionSpeedStatus() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetMcPresetMotionState() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__GetMcPresetMotionState
#[allow(missing_docs, non_camel_case_types)]
pub struct GetMcPresetMotionState;

impl rosidl_runtime_rs::Service for GetMcPresetMotionState {
    type Request = GetMcPresetMotionState_Request;
    type Response = GetMcPresetMotionState_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetMcPresetMotionState() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__SetMcInputSource() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__SetMcInputSource
#[allow(missing_docs, non_camel_case_types)]
pub struct SetMcInputSource;

impl rosidl_runtime_rs::Service for SetMcInputSource {
    type Request = SetMcInputSource_Request;
    type Response = SetMcInputSource_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__SetMcInputSource() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__SetMcPresetMotion() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__SetMcPresetMotion
#[allow(missing_docs, non_camel_case_types)]
pub struct SetMcPresetMotion;

impl rosidl_runtime_rs::Service for SetMcPresetMotion {
    type Request = SetMcPresetMotion_Request;
    type Response = SetMcPresetMotion_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__SetMcPresetMotion() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetStoredMapByName() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__GetStoredMapByName
#[allow(missing_docs, non_camel_case_types)]
pub struct GetStoredMapByName;

impl rosidl_runtime_rs::Service for GetStoredMapByName {
    type Request = GetStoredMapByName_Request;
    type Response = GetStoredMapByName_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetStoredMapByName() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetSystemState() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__GetSystemState
#[allow(missing_docs, non_camel_case_types)]
pub struct GetSystemState;

impl rosidl_runtime_rs::Service for GetSystemState {
    type Request = GetSystemState_Request;
    type Response = GetSystemState_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__GetSystemState() }
    }
}




#[link(name = "aimdk_msgs__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__MigrateSystemState() -> *const std::ffi::c_void;
}

// Corresponds to aimdk_msgs__srv__MigrateSystemState
#[allow(missing_docs, non_camel_case_types)]
pub struct MigrateSystemState;

impl rosidl_runtime_rs::Service for MigrateSystemState {
    type Request = MigrateSystemState_Request;
    type Response = MigrateSystemState_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__aimdk_msgs__srv__MigrateSystemState() }
    }
}


