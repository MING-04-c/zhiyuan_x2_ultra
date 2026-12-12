#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};




// Corresponds to aimdk_msgs__srv__ExecuteActionResource_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ExecuteActionResource_Request {
    /// ----------------------------------------------------
    /// 请求头
    pub header: super::msg::CommonRequest,


    // This member is not documented.
    #[allow(missing_docs)]
    pub resource_key: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub resource_version: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub slaves: Vec<super::msg::SlaveDevice>,

    /// 直接使用json
    pub meta: std::string::String,

}



impl Default for ExecuteActionResource_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::ExecuteActionResource_Request::default())
  }
}

impl rosidl_runtime_rs::Message for ExecuteActionResource_Request {
  type RmwMsg = super::srv::rmw::ExecuteActionResource_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        resource_key: msg.resource_key.as_str().into(),
        resource_version: msg.resource_version.as_str().into(),
        slaves: msg.slaves
          .into_iter()
          .map(|elem| super::msg::SlaveDevice::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        meta: msg.meta.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        resource_key: msg.resource_key.as_str().into(),
        resource_version: msg.resource_version.as_str().into(),
        slaves: msg.slaves
          .iter()
          .map(|elem| super::msg::SlaveDevice::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        meta: msg.meta.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonRequest::from_rmw_message(msg.header),
      resource_key: msg.resource_key.to_string(),
      resource_version: msg.resource_version.to_string(),
      slaves: msg.slaves
          .into_iter()
          .map(super::msg::SlaveDevice::from_rmw_message)
          .collect(),
      meta: msg.meta.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__srv__ExecuteActionResource_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ExecuteActionResource_Response {
    /// ----------------------------------------------------
    /// 响应头
    pub header: super::msg::CommonResponse,

}



impl Default for ExecuteActionResource_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::ExecuteActionResource_Response::default())
  }
}

impl rosidl_runtime_rs::Message for ExecuteActionResource_Response {
  type RmwMsg = super::srv::rmw::ExecuteActionResource_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonResponse::from_rmw_message(msg.header),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetRobotResources_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetRobotResources_Request {
    /// ----------------------------------------------------
    /// 请求头
    pub header: super::msg::CommonRequest,

}



impl Default for GetRobotResources_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetRobotResources_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetRobotResources_Request {
  type RmwMsg = super::srv::rmw::GetRobotResources_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonRequest::from_rmw_message(msg.header),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetRobotResources_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetRobotResources_Response {
    /// ----------------------------------------------------
    /// 响应头
    pub header: super::msg::CommonResponse,

    /// ----------------------------------------------------
    /// 机上资源信息
    pub robot_resources: Vec<super::msg::RobotResource>,

}



impl Default for GetRobotResources_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetRobotResources_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetRobotResources_Response {
  type RmwMsg = super::srv::rmw::GetRobotResources_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        robot_resources: msg.robot_resources
          .into_iter()
          .map(|elem| super::msg::RobotResource::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        robot_resources: msg.robot_resources
          .iter()
          .map(|elem| super::msg::RobotResource::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonResponse::from_rmw_message(msg.header),
      robot_resources: msg.robot_resources
          .into_iter()
          .map(super::msg::RobotResource::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GroupControlTimeSync_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GroupControlTimeSync_Request {
    /// ----------------------------------------------------
    /// 请求头
    pub header: super::msg::CommonRequest,

    /// ----------------------------------------------------
    /// 群控从节点
    pub slaves: Vec<super::msg::SlaveDevice>,

}



impl Default for GroupControlTimeSync_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GroupControlTimeSync_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GroupControlTimeSync_Request {
  type RmwMsg = super::srv::rmw::GroupControlTimeSync_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        slaves: msg.slaves
          .into_iter()
          .map(|elem| super::msg::SlaveDevice::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        slaves: msg.slaves
          .iter()
          .map(|elem| super::msg::SlaveDevice::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonRequest::from_rmw_message(msg.header),
      slaves: msg.slaves
          .into_iter()
          .map(super::msg::SlaveDevice::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GroupControlTimeSync_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GroupControlTimeSync_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::CommonResponse,

    /// 错误码
    pub error_code: i32,

    /// 错误信息
    pub error_msg: std::string::String,

}



impl Default for GroupControlTimeSync_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GroupControlTimeSync_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GroupControlTimeSync_Response {
  type RmwMsg = super::srv::rmw::GroupControlTimeSync_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        error_code: msg.error_code,
        error_msg: msg.error_msg.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      error_code: msg.error_code,
        error_msg: msg.error_msg.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonResponse::from_rmw_message(msg.header),
      error_code: msg.error_code,
      error_msg: msg.error_msg.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__srv__PlayEmoji_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayEmoji_Request {
    /// --------------------------------------------------------------------------------------------------------------
    /// 输入表情参数单独控制灯光播放
    /// --------------------------------------------------------------------------------------------------------------
    /// ----------------------------------------------------
    /// 请求头
    pub header: super::msg::CommonRequest,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::PlayEmoji_Request::default())
  }
}

impl rosidl_runtime_rs::Message for PlayEmoji_Request {
  type RmwMsg = super::srv::rmw::PlayEmoji_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        emotion_id: msg.emotion_id,
        mode: msg.mode,
        priority: msg.priority,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      emotion_id: msg.emotion_id,
      mode: msg.mode,
      priority: msg.priority,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonRequest::from_rmw_message(msg.header),
      emotion_id: msg.emotion_id,
      mode: msg.mode,
      priority: msg.priority,
    }
  }
}


// Corresponds to aimdk_msgs__srv__PlayEmoji_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayEmoji_Response {
    /// ---------------------------------------------------- resp
    /// 响应头
    pub header: super::msg::CommonResponse,

    /// -----------------------------------------------------
    ///  是否控制成功
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for PlayEmoji_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::PlayEmoji_Response::default())
  }
}

impl rosidl_runtime_rs::Message for PlayEmoji_Response {
  type RmwMsg = super::srv::rmw::PlayEmoji_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonResponse::from_rmw_message(msg.header),
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__srv__PlayEmojiGroup_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayEmojiGroup_Request {
    /// ----------------------------------------------------
    /// 请求头
    pub header: super::msg::CommonRequest,

    /// ----------------------------------------------------
    ///  表情 id 列表
    pub emotion_ids: Vec<u8>,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::PlayEmojiGroup_Request::default())
  }
}

impl rosidl_runtime_rs::Message for PlayEmojiGroup_Request {
  type RmwMsg = super::srv::rmw::PlayEmojiGroup_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        emotion_ids: msg.emotion_ids.as_slice().into(),
        mode: msg.mode,
        priority: msg.priority,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        emotion_ids: msg.emotion_ids.as_slice().into(),
      mode: msg.mode,
      priority: msg.priority,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonRequest::from_rmw_message(msg.header),
      emotion_ids: msg.emotion_ids.into(),
      mode: msg.mode,
      priority: msg.priority,
    }
  }
}


// Corresponds to aimdk_msgs__srv__PlayEmojiGroup_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayEmojiGroup_Response {
    /// ---------------------------------------------------- resp
    /// 响应头
    pub header: super::msg::CommonResponse,

    /// -----------------------------------------------------
    ///  是否控制成功
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for PlayEmojiGroup_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::PlayEmojiGroup_Response::default())
  }
}

impl rosidl_runtime_rs::Message for PlayEmojiGroup_Response {
  type RmwMsg = super::srv::rmw::PlayEmojiGroup_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonResponse::from_rmw_message(msg.header),
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__srv__PlayVideo_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayVideo_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::CommonRequest,

    /// ----------------------------------------------------
    /// 视频路径
    /// ----------------------------------------------------
    pub video_path: std::string::String,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::PlayVideo_Request::default())
  }
}

impl rosidl_runtime_rs::Message for PlayVideo_Request {
  type RmwMsg = super::srv::rmw::PlayVideo_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        video_path: msg.video_path.as_str().into(),
        mode: msg.mode,
        priority: msg.priority,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        video_path: msg.video_path.as_str().into(),
      mode: msg.mode,
      priority: msg.priority,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonRequest::from_rmw_message(msg.header),
      video_path: msg.video_path.to_string(),
      mode: msg.mode,
      priority: msg.priority,
    }
  }
}


// Corresponds to aimdk_msgs__srv__PlayVideo_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayVideo_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::CommonResponse,


    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for PlayVideo_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::PlayVideo_Response::default())
  }
}

impl rosidl_runtime_rs::Message for PlayVideo_Response {
  type RmwMsg = super::srv::rmw::PlayVideo_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonResponse::from_rmw_message(msg.header),
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__srv__PlayVideoGroup_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayVideoGroup_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::CommonRequest,

    /// ----------------------------------------------------
    /// 视频路径列表
    /// ----------------------------------------------------
    pub video_path_list: Vec<std::string::String>,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::PlayVideoGroup_Request::default())
  }
}

impl rosidl_runtime_rs::Message for PlayVideoGroup_Request {
  type RmwMsg = super::srv::rmw::PlayVideoGroup_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        video_path_list: msg.video_path_list
          .into_iter()
          .map(|elem| elem.as_str().into())
          .collect(),
        mode: msg.mode,
        priority: msg.priority,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        video_path_list: msg.video_path_list
          .iter()
          .map(|elem| elem.as_str().into())
          .collect(),
      mode: msg.mode,
      priority: msg.priority,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonRequest::from_rmw_message(msg.header),
      video_path_list: msg.video_path_list
          .into_iter()
          .map(|elem| elem.to_string())
          .collect(),
      mode: msg.mode,
      priority: msg.priority,
    }
  }
}


// Corresponds to aimdk_msgs__srv__PlayVideoGroup_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayVideoGroup_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::CommonResponse,


    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for PlayVideoGroup_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::PlayVideoGroup_Response::default())
  }
}

impl rosidl_runtime_rs::Message for PlayVideoGroup_Response {
  type RmwMsg = super::srv::rmw::PlayVideoGroup_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonResponse::from_rmw_message(msg.header),
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__srv__AbandonAudioFocus_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AbandonAudioFocus_Request {
    /// 请求头
    pub request: super::msg::CommonRequest,

    /// 请求焦点信息
    pub focus_requester: super::msg::FocusRequester,

}



impl Default for AbandonAudioFocus_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::AbandonAudioFocus_Request::default())
  }
}

impl rosidl_runtime_rs::Message for AbandonAudioFocus_Request {
  type RmwMsg = super::srv::rmw::AbandonAudioFocus_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.request)).into_owned(),
        focus_requester: super::msg::FocusRequester::into_rmw_message(std::borrow::Cow::Owned(msg.focus_requester)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.request)).into_owned(),
        focus_requester: super::msg::FocusRequester::into_rmw_message(std::borrow::Cow::Borrowed(&msg.focus_requester)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      request: super::msg::CommonRequest::from_rmw_message(msg.request),
      focus_requester: super::msg::FocusRequester::from_rmw_message(msg.focus_requester),
    }
  }
}


// Corresponds to aimdk_msgs__srv__AbandonAudioFocus_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AbandonAudioFocus_Response {
    /// ----------------------------------------------------
    /// response
    /// 响应头
    pub reponse: super::msg::CommonResponse,

    /// 请求结果
    pub focus_response: super::msg::FocusResponse,

}



impl Default for AbandonAudioFocus_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::AbandonAudioFocus_Response::default())
  }
}

impl rosidl_runtime_rs::Message for AbandonAudioFocus_Response {
  type RmwMsg = super::srv::rmw::AbandonAudioFocus_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.reponse)).into_owned(),
        focus_response: super::msg::FocusResponse::into_rmw_message(std::borrow::Cow::Owned(msg.focus_response)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.reponse)).into_owned(),
        focus_response: super::msg::FocusResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.focus_response)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      reponse: super::msg::CommonResponse::from_rmw_message(msg.reponse),
      focus_response: super::msg::FocusResponse::from_rmw_message(msg.focus_response),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetMute_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMute_Request {
    /// 请求头
    pub request: super::msg::CommonRequest,

}



impl Default for GetMute_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetMute_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetMute_Request {
  type RmwMsg = super::srv::rmw::GetMute_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.request)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.request)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      request: super::msg::CommonRequest::from_rmw_message(msg.request),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetMute_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMute_Response {
    /// ----------------------------------------------------
    /// response
    /// 响应头
    pub reponse: super::msg::CommonResponse,

    /// 当前静音状态
    pub is_mute: bool,

}



impl Default for GetMute_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetMute_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetMute_Response {
  type RmwMsg = super::srv::rmw::GetMute_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.reponse)).into_owned(),
        is_mute: msg.is_mute,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.reponse)).into_owned(),
      is_mute: msg.is_mute,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      reponse: super::msg::CommonResponse::from_rmw_message(msg.reponse),
      is_mute: msg.is_mute,
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetVolume_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetVolume_Request {
    /// 请求头
    pub request: super::msg::CommonRequest,

}



impl Default for GetVolume_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetVolume_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetVolume_Request {
  type RmwMsg = super::srv::rmw::GetVolume_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.request)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.request)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      request: super::msg::CommonRequest::from_rmw_message(msg.request),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetVolume_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetVolume_Response {
    /// ----------------------------------------------------
    /// response
    /// 响应头
    pub reponse: super::msg::CommonResponse,

    /// 当前音量（0~100）
    pub audio_volume: u32,

}



impl Default for GetVolume_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetVolume_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetVolume_Response {
  type RmwMsg = super::srv::rmw::GetVolume_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.reponse)).into_owned(),
        audio_volume: msg.audio_volume,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.reponse)).into_owned(),
      audio_volume: msg.audio_volume,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      reponse: super::msg::CommonResponse::from_rmw_message(msg.reponse),
      audio_volume: msg.audio_volume,
    }
  }
}


// Corresponds to aimdk_msgs__srv__PlayAudioFile_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayAudioFile_Request {
    /// 请求头
    pub request: super::msg::CommonRequest,

    /// 必要项，文件信息
    pub file: super::msg::AudioFile,

    /// 可选项，指定时刻播放，默认立即播放
    pub play_stamps: builtin_interfaces::msg::Time,

}



impl Default for PlayAudioFile_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::PlayAudioFile_Request::default())
  }
}

impl rosidl_runtime_rs::Message for PlayAudioFile_Request {
  type RmwMsg = super::srv::rmw::PlayAudioFile_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.request)).into_owned(),
        file: super::msg::AudioFile::into_rmw_message(std::borrow::Cow::Owned(msg.file)).into_owned(),
        play_stamps: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Owned(msg.play_stamps)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.request)).into_owned(),
        file: super::msg::AudioFile::into_rmw_message(std::borrow::Cow::Borrowed(&msg.file)).into_owned(),
        play_stamps: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Borrowed(&msg.play_stamps)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      request: super::msg::CommonRequest::from_rmw_message(msg.request),
      file: super::msg::AudioFile::from_rmw_message(msg.file),
      play_stamps: builtin_interfaces::msg::Time::from_rmw_message(msg.play_stamps),
    }
  }
}


// Corresponds to aimdk_msgs__srv__PlayAudioFile_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayAudioFile_Response {
    /// ----------------------------------------------------
    /// response
    /// 响应头
    pub reponse: super::msg::CommonResponse,

}



impl Default for PlayAudioFile_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::PlayAudioFile_Response::default())
  }
}

impl rosidl_runtime_rs::Message for PlayAudioFile_Response {
  type RmwMsg = super::srv::rmw::PlayAudioFile_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.reponse)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.reponse)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      reponse: super::msg::CommonResponse::from_rmw_message(msg.reponse),
    }
  }
}


// Corresponds to aimdk_msgs__srv__RequestAudioFocus_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RequestAudioFocus_Request {
    /// 请求头
    pub request: super::msg::CommonRequest,

    /// 请求焦点信息
    pub focus_requester: super::msg::FocusRequester,

}



impl Default for RequestAudioFocus_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::RequestAudioFocus_Request::default())
  }
}

impl rosidl_runtime_rs::Message for RequestAudioFocus_Request {
  type RmwMsg = super::srv::rmw::RequestAudioFocus_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.request)).into_owned(),
        focus_requester: super::msg::FocusRequester::into_rmw_message(std::borrow::Cow::Owned(msg.focus_requester)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.request)).into_owned(),
        focus_requester: super::msg::FocusRequester::into_rmw_message(std::borrow::Cow::Borrowed(&msg.focus_requester)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      request: super::msg::CommonRequest::from_rmw_message(msg.request),
      focus_requester: super::msg::FocusRequester::from_rmw_message(msg.focus_requester),
    }
  }
}


// Corresponds to aimdk_msgs__srv__RequestAudioFocus_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RequestAudioFocus_Response {
    /// ----------------------------------------------------
    /// response
    /// 响应头
    pub reponse: super::msg::CommonResponse,

    /// 请求结果
    pub focus_response: super::msg::FocusResponse,

}



impl Default for RequestAudioFocus_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::RequestAudioFocus_Response::default())
  }
}

impl rosidl_runtime_rs::Message for RequestAudioFocus_Response {
  type RmwMsg = super::srv::rmw::RequestAudioFocus_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.reponse)).into_owned(),
        focus_response: super::msg::FocusResponse::into_rmw_message(std::borrow::Cow::Owned(msg.focus_response)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.reponse)).into_owned(),
        focus_response: super::msg::FocusResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.focus_response)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      reponse: super::msg::CommonResponse::from_rmw_message(msg.reponse),
      focus_response: super::msg::FocusResponse::from_rmw_message(msg.focus_response),
    }
  }
}


// Corresponds to aimdk_msgs__srv__SetMute_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMute_Request {
    /// 请求头
    pub request: super::msg::CommonRequest,

    /// 请求静音状态
    /// true(mute)
    /// false(unmute)
    pub is_mute: bool,

}



impl Default for SetMute_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetMute_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetMute_Request {
  type RmwMsg = super::srv::rmw::SetMute_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.request)).into_owned(),
        is_mute: msg.is_mute,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.request)).into_owned(),
      is_mute: msg.is_mute,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      request: super::msg::CommonRequest::from_rmw_message(msg.request),
      is_mute: msg.is_mute,
    }
  }
}


// Corresponds to aimdk_msgs__srv__SetMute_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMute_Response {
    /// ----------------------------------------------------
    /// response
    /// 响应头
    pub reponse: super::msg::CommonResponse,

    /// 当前静音状态
    pub is_mute: bool,

}



impl Default for SetMute_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetMute_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetMute_Response {
  type RmwMsg = super::srv::rmw::SetMute_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.reponse)).into_owned(),
        is_mute: msg.is_mute,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.reponse)).into_owned(),
      is_mute: msg.is_mute,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      reponse: super::msg::CommonResponse::from_rmw_message(msg.reponse),
      is_mute: msg.is_mute,
    }
  }
}


// Corresponds to aimdk_msgs__srv__SetVolume_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetVolume_Request {
    /// 请求头
    pub request: super::msg::CommonRequest,

    /// 请求音量（0~100）
    pub audio_volume: u32,

}



impl Default for SetVolume_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetVolume_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetVolume_Request {
  type RmwMsg = super::srv::rmw::SetVolume_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.request)).into_owned(),
        audio_volume: msg.audio_volume,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.request)).into_owned(),
      audio_volume: msg.audio_volume,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      request: super::msg::CommonRequest::from_rmw_message(msg.request),
      audio_volume: msg.audio_volume,
    }
  }
}


// Corresponds to aimdk_msgs__srv__SetVolume_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetVolume_Response {
    /// ----------------------------------------------------
    /// response
    /// 响应头
    pub reponse: super::msg::CommonResponse,

    /// 播放音量（0~100）
    pub audio_volume: u32,

}



impl Default for SetVolume_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetVolume_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetVolume_Response {
  type RmwMsg = super::srv::rmw::SetVolume_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.reponse)).into_owned(),
        audio_volume: msg.audio_volume,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.reponse)).into_owned(),
      audio_volume: msg.audio_volume,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      reponse: super::msg::CommonResponse::from_rmw_message(msg.reponse),
      audio_volume: msg.audio_volume,
    }
  }
}


// Corresponds to aimdk_msgs__srv__StopAudioPlay_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct StopAudioPlay_Request {
    /// 请求头
    pub request: super::msg::CommonRequest,

}



impl Default for StopAudioPlay_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::StopAudioPlay_Request::default())
  }
}

impl rosidl_runtime_rs::Message for StopAudioPlay_Request {
  type RmwMsg = super::srv::rmw::StopAudioPlay_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.request)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.request)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      request: super::msg::CommonRequest::from_rmw_message(msg.request),
    }
  }
}


// Corresponds to aimdk_msgs__srv__StopAudioPlay_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct StopAudioPlay_Response {
    /// ----------------------------------------------------
    /// response
    /// 响应头
    pub reponse: super::msg::CommonResponse,

}



impl Default for StopAudioPlay_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::StopAudioPlay_Response::default())
  }
}

impl rosidl_runtime_rs::Message for StopAudioPlay_Response {
  type RmwMsg = super::srv::rmw::StopAudioPlay_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.reponse)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.reponse)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      reponse: super::msg::CommonResponse::from_rmw_message(msg.reponse),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetAllJointState_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetAllJointState_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub request: super::msg::CommonRequest,

}



impl Default for GetAllJointState_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetAllJointState_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetAllJointState_Request {
  type RmwMsg = super::srv::rmw::GetAllJointState_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.request)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.request)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      request: super::msg::CommonRequest::from_rmw_message(msg.request),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetAllJointState_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetAllJointState_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub reponse: super::msg::CommonResponse,


    // This member is not documented.
    #[allow(missing_docs)]
    pub head_joints: Vec<super::msg::JointState>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub arm_joints: Vec<super::msg::JointState>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub waist_joints: Vec<super::msg::JointState>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub leg_joints: Vec<super::msg::JointState>,

}



impl Default for GetAllJointState_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetAllJointState_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetAllJointState_Response {
  type RmwMsg = super::srv::rmw::GetAllJointState_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.reponse)).into_owned(),
        head_joints: msg.head_joints
          .into_iter()
          .map(|elem| super::msg::JointState::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        arm_joints: msg.arm_joints
          .into_iter()
          .map(|elem| super::msg::JointState::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        waist_joints: msg.waist_joints
          .into_iter()
          .map(|elem| super::msg::JointState::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        leg_joints: msg.leg_joints
          .into_iter()
          .map(|elem| super::msg::JointState::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.reponse)).into_owned(),
        head_joints: msg.head_joints
          .iter()
          .map(|elem| super::msg::JointState::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        arm_joints: msg.arm_joints
          .iter()
          .map(|elem| super::msg::JointState::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        waist_joints: msg.waist_joints
          .iter()
          .map(|elem| super::msg::JointState::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        leg_joints: msg.leg_joints
          .iter()
          .map(|elem| super::msg::JointState::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      reponse: super::msg::CommonResponse::from_rmw_message(msg.reponse),
      head_joints: msg.head_joints
          .into_iter()
          .map(super::msg::JointState::from_rmw_message)
          .collect(),
      arm_joints: msg.arm_joints
          .into_iter()
          .map(super::msg::JointState::from_rmw_message)
          .collect(),
      waist_joints: msg.waist_joints
          .into_iter()
          .map(super::msg::JointState::from_rmw_message)
          .collect(),
      leg_joints: msg.leg_joints
          .into_iter()
          .map(super::msg::JointState::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetHandType_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetHandType_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub request: super::msg::CommonRequest,

}



impl Default for GetHandType_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetHandType_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetHandType_Request {
  type RmwMsg = super::srv::rmw::GetHandType_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.request)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.request)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      request: super::msg::CommonRequest::from_rmw_message(msg.request),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetHandType_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetHandType_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub reponse: super::msg::CommonResponse,


    // This member is not documented.
    #[allow(missing_docs)]
    pub left_hands_type: super::msg::HandType,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right_hands_type: super::msg::HandType,

}



impl Default for GetHandType_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetHandType_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetHandType_Response {
  type RmwMsg = super::srv::rmw::GetHandType_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.reponse)).into_owned(),
        left_hands_type: super::msg::HandType::into_rmw_message(std::borrow::Cow::Owned(msg.left_hands_type)).into_owned(),
        right_hands_type: super::msg::HandType::into_rmw_message(std::borrow::Cow::Owned(msg.right_hands_type)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reponse: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.reponse)).into_owned(),
        left_hands_type: super::msg::HandType::into_rmw_message(std::borrow::Cow::Borrowed(&msg.left_hands_type)).into_owned(),
        right_hands_type: super::msg::HandType::into_rmw_message(std::borrow::Cow::Borrowed(&msg.right_hands_type)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      reponse: super::msg::CommonResponse::from_rmw_message(msg.reponse),
      left_hands_type: super::msg::HandType::from_rmw_message(msg.left_hands_type),
      right_hands_type: super::msg::HandType::from_rmw_message(msg.right_hands_type),
    }
  }
}


// Corresponds to aimdk_msgs__srv__SetPmuLed_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetPmuLed_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub request: super::msg::CommonRequest,

    /// 来源追踪
    pub trace_id: std::string::String,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetPmuLed_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetPmuLed_Request {
  type RmwMsg = super::srv::rmw::SetPmuLed_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.request)).into_owned(),
        trace_id: msg.trace_id.as_str().into(),
        led_strip_mode: msg.led_strip_mode,
        r: msg.r,
        g: msg.g,
        b: msg.b,
        priority: msg.priority,
        reset_priority: msg.reset_priority,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.request)).into_owned(),
        trace_id: msg.trace_id.as_str().into(),
      led_strip_mode: msg.led_strip_mode,
      r: msg.r,
      g: msg.g,
      b: msg.b,
      priority: msg.priority,
      reset_priority: msg.reset_priority,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      request: super::msg::CommonRequest::from_rmw_message(msg.request),
      trace_id: msg.trace_id.to_string(),
      led_strip_mode: msg.led_strip_mode,
      r: msg.r,
      g: msg.g,
      b: msg.b,
      priority: msg.priority,
      reset_priority: msg.reset_priority,
    }
  }
}


// Corresponds to aimdk_msgs__srv__SetPmuLed_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetPmuLed_Response {
    /// 响应头
    pub header: super::msg::ResponseHeader,

    /// 设置是否成功
    pub status_code: u16,

}



impl Default for SetPmuLed_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetPmuLed_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetPmuLed_Response {
  type RmwMsg = super::srv::rmw::SetPmuLed_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::ResponseHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        status_code: msg.status_code,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::ResponseHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      status_code: msg.status_code,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::ResponseHeader::from_rmw_message(msg.header),
      status_code: msg.status_code,
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetHdsEventHistory_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetHdsEventHistory_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::RequestHeader,

    /// 过滤条件
    pub query: super::msg::HdsEventQuery,

}



impl Default for GetHdsEventHistory_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetHdsEventHistory_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetHdsEventHistory_Request {
  type RmwMsg = super::srv::rmw::GetHdsEventHistory_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::RequestHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        query: super::msg::HdsEventQuery::into_rmw_message(std::borrow::Cow::Owned(msg.query)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::RequestHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        query: super::msg::HdsEventQuery::into_rmw_message(std::borrow::Cow::Borrowed(&msg.query)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::RequestHeader::from_rmw_message(msg.header),
      query: super::msg::HdsEventQuery::from_rmw_message(msg.query),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetHdsEventHistory_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetHdsEventHistory_Response {
    /// 响应头
    pub header: super::msg::ResponseHeader,

    /// 历史事件记录
    pub records: Vec<super::msg::HdsEventRecord>,

    /// 满足过滤条件的总记录数
    pub total_count: u32,

    /// 是否还有更多数据
    pub has_more: bool,

}



impl Default for GetHdsEventHistory_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetHdsEventHistory_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetHdsEventHistory_Response {
  type RmwMsg = super::srv::rmw::GetHdsEventHistory_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::ResponseHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        records: msg.records
          .into_iter()
          .map(|elem| super::msg::HdsEventRecord::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        total_count: msg.total_count,
        has_more: msg.has_more,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::ResponseHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        records: msg.records
          .iter()
          .map(|elem| super::msg::HdsEventRecord::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      total_count: msg.total_count,
      has_more: msg.has_more,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::ResponseHeader::from_rmw_message(msg.header),
      records: msg.records
          .into_iter()
          .map(super::msg::HdsEventRecord::from_rmw_message)
          .collect(),
      total_count: msg.total_count,
      has_more: msg.has_more,
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetMicSourceRequest_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMicSourceRequest_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::CommonRequest,

}



impl Default for GetMicSourceRequest_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetMicSourceRequest_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetMicSourceRequest_Request {
  type RmwMsg = super::srv::rmw::GetMicSourceRequest_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonRequest::from_rmw_message(msg.header),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetMicSourceRequest_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMicSourceRequest_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::CommonResponse,


    // This member is not documented.
    #[allow(missing_docs)]
    pub mic_source: u32,

}



impl Default for GetMicSourceRequest_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetMicSourceRequest_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetMicSourceRequest_Response {
  type RmwMsg = super::srv::rmw::GetMicSourceRequest_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        mic_source: msg.mic_source,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      mic_source: msg.mic_source,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonResponse::from_rmw_message(msg.header),
      mic_source: msg.mic_source,
    }
  }
}


// Corresponds to aimdk_msgs__srv__PlayTts_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayTts_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::CommonRequest,


    // This member is not documented.
    #[allow(missing_docs)]
    pub tts_req: super::msg::PlayTtsRequest,

}



impl Default for PlayTts_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::PlayTts_Request::default())
  }
}

impl rosidl_runtime_rs::Message for PlayTts_Request {
  type RmwMsg = super::srv::rmw::PlayTts_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        tts_req: super::msg::PlayTtsRequest::into_rmw_message(std::borrow::Cow::Owned(msg.tts_req)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        tts_req: super::msg::PlayTtsRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.tts_req)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonRequest::from_rmw_message(msg.header),
      tts_req: super::msg::PlayTtsRequest::from_rmw_message(msg.tts_req),
    }
  }
}


// Corresponds to aimdk_msgs__srv__PlayTts_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayTts_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::CommonResponse,


    // This member is not documented.
    #[allow(missing_docs)]
    pub tts_resp: super::msg::PlayTtsResponse,

}



impl Default for PlayTts_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::PlayTts_Response::default())
  }
}

impl rosidl_runtime_rs::Message for PlayTts_Response {
  type RmwMsg = super::srv::rmw::PlayTts_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        tts_resp: super::msg::PlayTtsResponse::into_rmw_message(std::borrow::Cow::Owned(msg.tts_resp)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        tts_resp: super::msg::PlayTtsResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.tts_resp)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonResponse::from_rmw_message(msg.header),
      tts_resp: super::msg::PlayTtsResponse::from_rmw_message(msg.tts_resp),
    }
  }
}


// Corresponds to aimdk_msgs__srv__SetAgentPropertiesRequest_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetAgentPropertiesRequest_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::CommonRequest,


    // This member is not documented.
    #[allow(missing_docs)]
    pub contents: super::msg::AgentProperties,

}



impl Default for SetAgentPropertiesRequest_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetAgentPropertiesRequest_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetAgentPropertiesRequest_Request {
  type RmwMsg = super::srv::rmw::SetAgentPropertiesRequest_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        contents: super::msg::AgentProperties::into_rmw_message(std::borrow::Cow::Owned(msg.contents)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        contents: super::msg::AgentProperties::into_rmw_message(std::borrow::Cow::Borrowed(&msg.contents)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonRequest::from_rmw_message(msg.header),
      contents: super::msg::AgentProperties::from_rmw_message(msg.contents),
    }
  }
}


// Corresponds to aimdk_msgs__srv__SetAgentPropertiesRequest_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetAgentPropertiesRequest_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::CommonResponse,

}



impl Default for SetAgentPropertiesRequest_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetAgentPropertiesRequest_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetAgentPropertiesRequest_Response {
  type RmwMsg = super::srv::rmw::SetAgentPropertiesRequest_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonResponse::from_rmw_message(msg.header),
    }
  }
}


// Corresponds to aimdk_msgs__srv__SetMicSourceRequest_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMicSourceRequest_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::CommonRequest,


    // This member is not documented.
    #[allow(missing_docs)]
    pub mic_source: u32,

}



impl Default for SetMicSourceRequest_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetMicSourceRequest_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetMicSourceRequest_Request {
  type RmwMsg = super::srv::rmw::SetMicSourceRequest_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        mic_source: msg.mic_source,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      mic_source: msg.mic_source,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonRequest::from_rmw_message(msg.header),
      mic_source: msg.mic_source,
    }
  }
}


// Corresponds to aimdk_msgs__srv__SetMicSourceRequest_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMicSourceRequest_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::CommonResponse,

}



impl Default for SetMicSourceRequest_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetMicSourceRequest_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetMicSourceRequest_Response {
  type RmwMsg = super::srv::rmw::SetMicSourceRequest_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonResponse::from_rmw_message(msg.header),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetMcAction_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMcAction_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub request: super::msg::CommonRequest,

}



impl Default for GetMcAction_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetMcAction_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetMcAction_Request {
  type RmwMsg = super::srv::rmw::GetMcAction_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.request)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.request)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      request: super::msg::CommonRequest::from_rmw_message(msg.request),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetMcAction_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMcAction_Response {
    /// 响应头
    pub header: super::msg::ResponseHeader,

    /// Action信息
    pub info: super::msg::McActionInfo,

}



impl Default for GetMcAction_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetMcAction_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetMcAction_Response {
  type RmwMsg = super::srv::rmw::GetMcAction_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::ResponseHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        info: super::msg::McActionInfo::into_rmw_message(std::borrow::Cow::Owned(msg.info)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::ResponseHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        info: super::msg::McActionInfo::into_rmw_message(std::borrow::Cow::Borrowed(&msg.info)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::ResponseHeader::from_rmw_message(msg.header),
      info: super::msg::McActionInfo::from_rmw_message(msg.info),
    }
  }
}


// Corresponds to aimdk_msgs__srv__SetMcAction_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMcAction_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::RequestHeader,

    /// 输入源
    pub source: std::string::String,

    /// Action命令
    pub command: super::msg::McActionCommand,

}



impl Default for SetMcAction_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetMcAction_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetMcAction_Request {
  type RmwMsg = super::srv::rmw::SetMcAction_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::RequestHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        source: msg.source.as_str().into(),
        command: super::msg::McActionCommand::into_rmw_message(std::borrow::Cow::Owned(msg.command)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::RequestHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        source: msg.source.as_str().into(),
        command: super::msg::McActionCommand::into_rmw_message(std::borrow::Cow::Borrowed(&msg.command)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::RequestHeader::from_rmw_message(msg.header),
      source: msg.source.to_string(),
      command: super::msg::McActionCommand::from_rmw_message(msg.command),
    }
  }
}


// Corresponds to aimdk_msgs__srv__SetMcAction_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMcAction_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub response: super::msg::CommonResponse,

}



impl Default for SetMcAction_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetMcAction_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetMcAction_Response {
  type RmwMsg = super::srv::rmw::SetMcAction_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        response: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.response)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        response: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.response)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      response: super::msg::CommonResponse::from_rmw_message(msg.response),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetCurrentInputSource_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentInputSource_Request {
    /// Request 部分
    pub request: super::msg::CommonRequest,

}



impl Default for GetCurrentInputSource_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetCurrentInputSource_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetCurrentInputSource_Request {
  type RmwMsg = super::srv::rmw::GetCurrentInputSource_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.request)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.request)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      request: super::msg::CommonRequest::from_rmw_message(msg.request),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetCurrentInputSource_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentInputSource_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub response: super::msg::CommonTaskResponse,


    // This member is not documented.
    #[allow(missing_docs)]
    pub input_source: super::msg::McInputSource,

}



impl Default for GetCurrentInputSource_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetCurrentInputSource_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetCurrentInputSource_Response {
  type RmwMsg = super::srv::rmw::GetCurrentInputSource_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        response: super::msg::CommonTaskResponse::into_rmw_message(std::borrow::Cow::Owned(msg.response)).into_owned(),
        input_source: super::msg::McInputSource::into_rmw_message(std::borrow::Cow::Owned(msg.input_source)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        response: super::msg::CommonTaskResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.response)).into_owned(),
        input_source: super::msg::McInputSource::into_rmw_message(std::borrow::Cow::Borrowed(&msg.input_source)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      response: super::msg::CommonTaskResponse::from_rmw_message(msg.response),
      input_source: super::msg::McInputSource::from_rmw_message(msg.input_source),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMcLocomotionSpeedStatus_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub request: super::msg::CommonRequest,

}



impl Default for GetMcLocomotionSpeedStatus_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetMcLocomotionSpeedStatus_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetMcLocomotionSpeedStatus_Request {
  type RmwMsg = super::srv::rmw::GetMcLocomotionSpeedStatus_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.request)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.request)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      request: super::msg::CommonRequest::from_rmw_message(msg.request),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetMcLocomotionSpeedStatus_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMcLocomotionSpeedStatus_Response {
    /// 响应头
    pub header: super::msg::ResponseHeader,

    /// current speed mode and speed bounds
    pub current_speed_status: super::msg::McLocomotionSpeedStatus,

    /// none
    pub none_speed_status: super::msg::McLocomotionSpeedStatus,

    /// low
    pub low_speed_status: super::msg::McLocomotionSpeedStatus,

    /// medium
    pub medium_speed_status: super::msg::McLocomotionSpeedStatus,

    /// high
    pub high_speed_status: super::msg::McLocomotionSpeedStatus,

    /// locomotion_step
    pub step_speed_status: super::msg::McLocomotionSpeedStatus,

}



impl Default for GetMcLocomotionSpeedStatus_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetMcLocomotionSpeedStatus_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetMcLocomotionSpeedStatus_Response {
  type RmwMsg = super::srv::rmw::GetMcLocomotionSpeedStatus_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::ResponseHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        current_speed_status: super::msg::McLocomotionSpeedStatus::into_rmw_message(std::borrow::Cow::Owned(msg.current_speed_status)).into_owned(),
        none_speed_status: super::msg::McLocomotionSpeedStatus::into_rmw_message(std::borrow::Cow::Owned(msg.none_speed_status)).into_owned(),
        low_speed_status: super::msg::McLocomotionSpeedStatus::into_rmw_message(std::borrow::Cow::Owned(msg.low_speed_status)).into_owned(),
        medium_speed_status: super::msg::McLocomotionSpeedStatus::into_rmw_message(std::borrow::Cow::Owned(msg.medium_speed_status)).into_owned(),
        high_speed_status: super::msg::McLocomotionSpeedStatus::into_rmw_message(std::borrow::Cow::Owned(msg.high_speed_status)).into_owned(),
        step_speed_status: super::msg::McLocomotionSpeedStatus::into_rmw_message(std::borrow::Cow::Owned(msg.step_speed_status)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::ResponseHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        current_speed_status: super::msg::McLocomotionSpeedStatus::into_rmw_message(std::borrow::Cow::Borrowed(&msg.current_speed_status)).into_owned(),
        none_speed_status: super::msg::McLocomotionSpeedStatus::into_rmw_message(std::borrow::Cow::Borrowed(&msg.none_speed_status)).into_owned(),
        low_speed_status: super::msg::McLocomotionSpeedStatus::into_rmw_message(std::borrow::Cow::Borrowed(&msg.low_speed_status)).into_owned(),
        medium_speed_status: super::msg::McLocomotionSpeedStatus::into_rmw_message(std::borrow::Cow::Borrowed(&msg.medium_speed_status)).into_owned(),
        high_speed_status: super::msg::McLocomotionSpeedStatus::into_rmw_message(std::borrow::Cow::Borrowed(&msg.high_speed_status)).into_owned(),
        step_speed_status: super::msg::McLocomotionSpeedStatus::into_rmw_message(std::borrow::Cow::Borrowed(&msg.step_speed_status)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::ResponseHeader::from_rmw_message(msg.header),
      current_speed_status: super::msg::McLocomotionSpeedStatus::from_rmw_message(msg.current_speed_status),
      none_speed_status: super::msg::McLocomotionSpeedStatus::from_rmw_message(msg.none_speed_status),
      low_speed_status: super::msg::McLocomotionSpeedStatus::from_rmw_message(msg.low_speed_status),
      medium_speed_status: super::msg::McLocomotionSpeedStatus::from_rmw_message(msg.medium_speed_status),
      high_speed_status: super::msg::McLocomotionSpeedStatus::from_rmw_message(msg.high_speed_status),
      step_speed_status: super::msg::McLocomotionSpeedStatus::from_rmw_message(msg.step_speed_status),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetMcPresetMotionState_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMcPresetMotionState_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub request: super::msg::CommonTaskRequest,

}



impl Default for GetMcPresetMotionState_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetMcPresetMotionState_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetMcPresetMotionState_Request {
  type RmwMsg = super::srv::rmw::GetMcPresetMotionState_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonTaskRequest::into_rmw_message(std::borrow::Cow::Owned(msg.request)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonTaskRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.request)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      request: super::msg::CommonTaskRequest::from_rmw_message(msg.request),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetMcPresetMotionState_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMcPresetMotionState_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub response: super::msg::CommonTaskResponse,

}



impl Default for GetMcPresetMotionState_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetMcPresetMotionState_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetMcPresetMotionState_Response {
  type RmwMsg = super::srv::rmw::GetMcPresetMotionState_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        response: super::msg::CommonTaskResponse::into_rmw_message(std::borrow::Cow::Owned(msg.response)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        response: super::msg::CommonTaskResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.response)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      response: super::msg::CommonTaskResponse::from_rmw_message(msg.response),
    }
  }
}


// Corresponds to aimdk_msgs__srv__SetMcInputSource_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMcInputSource_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub request: super::msg::CommonRequest,

    /// ADD MODIFY DELETE DISABLE ENABLE
    pub action: super::msg::McInputAction,


    // This member is not documented.
    #[allow(missing_docs)]
    pub input_source: super::msg::McInputSource,

}



impl Default for SetMcInputSource_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetMcInputSource_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetMcInputSource_Request {
  type RmwMsg = super::srv::rmw::SetMcInputSource_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.request)).into_owned(),
        action: super::msg::McInputAction::into_rmw_message(std::borrow::Cow::Owned(msg.action)).into_owned(),
        input_source: super::msg::McInputSource::into_rmw_message(std::borrow::Cow::Owned(msg.input_source)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        request: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.request)).into_owned(),
        action: super::msg::McInputAction::into_rmw_message(std::borrow::Cow::Borrowed(&msg.action)).into_owned(),
        input_source: super::msg::McInputSource::into_rmw_message(std::borrow::Cow::Borrowed(&msg.input_source)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      request: super::msg::CommonRequest::from_rmw_message(msg.request),
      action: super::msg::McInputAction::from_rmw_message(msg.action),
      input_source: super::msg::McInputSource::from_rmw_message(msg.input_source),
    }
  }
}


// Corresponds to aimdk_msgs__srv__SetMcInputSource_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMcInputSource_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub response: super::msg::CommonTaskResponse,

}



impl Default for SetMcInputSource_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetMcInputSource_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetMcInputSource_Response {
  type RmwMsg = super::srv::rmw::SetMcInputSource_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        response: super::msg::CommonTaskResponse::into_rmw_message(std::borrow::Cow::Owned(msg.response)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        response: super::msg::CommonTaskResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.response)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      response: super::msg::CommonTaskResponse::from_rmw_message(msg.response),
    }
  }
}


// Corresponds to aimdk_msgs__srv__SetMcPresetMotion_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMcPresetMotion_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::RequestHeader,

    /// 输入源
    pub input_source: super::msg::McInputSource,

    /// 控制区域
    pub area: super::msg::McControlArea,

    /// 预设动作
    pub motion: super::msg::McPresetMotion,

    /// 是否打断前一个动作
    pub interrupt: bool,

    /// 自定义动作地址
    pub ani_path: std::string::String,

    /// 动作运行时间，0代表立刻运行，单位: ms (UNIX时间)
    pub play_timestamp: u64,

}



impl Default for SetMcPresetMotion_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetMcPresetMotion_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetMcPresetMotion_Request {
  type RmwMsg = super::srv::rmw::SetMcPresetMotion_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::RequestHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        input_source: super::msg::McInputSource::into_rmw_message(std::borrow::Cow::Owned(msg.input_source)).into_owned(),
        area: super::msg::McControlArea::into_rmw_message(std::borrow::Cow::Owned(msg.area)).into_owned(),
        motion: super::msg::McPresetMotion::into_rmw_message(std::borrow::Cow::Owned(msg.motion)).into_owned(),
        interrupt: msg.interrupt,
        ani_path: msg.ani_path.as_str().into(),
        play_timestamp: msg.play_timestamp,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::RequestHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        input_source: super::msg::McInputSource::into_rmw_message(std::borrow::Cow::Borrowed(&msg.input_source)).into_owned(),
        area: super::msg::McControlArea::into_rmw_message(std::borrow::Cow::Borrowed(&msg.area)).into_owned(),
        motion: super::msg::McPresetMotion::into_rmw_message(std::borrow::Cow::Borrowed(&msg.motion)).into_owned(),
      interrupt: msg.interrupt,
        ani_path: msg.ani_path.as_str().into(),
      play_timestamp: msg.play_timestamp,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::RequestHeader::from_rmw_message(msg.header),
      input_source: super::msg::McInputSource::from_rmw_message(msg.input_source),
      area: super::msg::McControlArea::from_rmw_message(msg.area),
      motion: super::msg::McPresetMotion::from_rmw_message(msg.motion),
      interrupt: msg.interrupt,
      ani_path: msg.ani_path.to_string(),
      play_timestamp: msg.play_timestamp,
    }
  }
}


// Corresponds to aimdk_msgs__srv__SetMcPresetMotion_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetMcPresetMotion_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub response: super::msg::CommonTaskResponse,

}



impl Default for SetMcPresetMotion_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetMcPresetMotion_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetMcPresetMotion_Response {
  type RmwMsg = super::srv::rmw::SetMcPresetMotion_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        response: super::msg::CommonTaskResponse::into_rmw_message(std::borrow::Cow::Owned(msg.response)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        response: super::msg::CommonTaskResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.response)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      response: super::msg::CommonTaskResponse::from_rmw_message(msg.response),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetStoredMapByName_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetStoredMapByName_Request {
    /// 请求数据头
    pub header: std_msgs::msg::Header,

    /// -------------------------------------------------------------
    /// 地图名称
    pub map_name: std::string::String,

}



impl Default for GetStoredMapByName_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetStoredMapByName_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetStoredMapByName_Request {
  type RmwMsg = super::srv::rmw::GetStoredMapByName_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        map_name: msg.map_name.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        map_name: msg.map_name.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      map_name: msg.map_name.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetStoredMapByName_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetStoredMapByName_Response {
    /// 接口返回码, 0代表成功，其他错误码有各自含义
    pub code: u64,

    /// -------------------------------------------------------------
    /// 响应数据头
    pub header: std_msgs::msg::Header,

    /// -------------------------------------------------------------
    /// 地图信息, 包含了长宽，分辨率等信息
    pub map_info: nav_msgs::msg::MapMetaData,

    /// -------------------------------------------------------------
    /// 拓扑信息
    /// 相应地图的版本号
    pub map_version: u64,

    /// -------------------------------------------------------------
    /// 地图路径, 地图保存的png路径
    pub map_path: std::string::String,

    /// -------------------------------------------------------------
    /// 地图数据 单通道数据，三个值-1，100，0 (此字段暂时因T2跨板通信保留)
    pub data: Vec<i8>,

    /// -------------------------------------------------------------
    /// 导航点拓扑信息，二维位姿，已变换到世界坐标系下
    pub navi_points: Vec<super::msg::NaviPoint>,

    /// -------------------------------------------------------------
    /// 二维码点拓扑信息
    pub qr_points: Vec<super::msg::QRPoint>,

    /// -------------------------------------------------------------
    /// 高精度点拓扑信息
    pub hr_points: Vec<super::msg::HRPoint>,

    /// -------------------------------------------------------------
    /// 路径拓扑信息
    pub paths: Vec<super::msg::Path>,

    /// -------------------------------------------------------------
    /// 拓扑信息
    /// 区域拓扑信息，当前仅包含虚拟墙信息
    pub regions: Vec<super::msg::Region>,

    /// -------------------------------------------------------------
    /// 地图ID
    pub map_id: u64,

}



impl Default for GetStoredMapByName_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetStoredMapByName_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetStoredMapByName_Response {
  type RmwMsg = super::srv::rmw::GetStoredMapByName_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        code: msg.code,
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        map_info: nav_msgs::msg::MapMetaData::into_rmw_message(std::borrow::Cow::Owned(msg.map_info)).into_owned(),
        map_version: msg.map_version,
        map_path: msg.map_path.as_str().into(),
        data: msg.data.as_slice().into(),
        navi_points: msg.navi_points
          .into_iter()
          .map(|elem| super::msg::NaviPoint::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        qr_points: msg.qr_points
          .into_iter()
          .map(|elem| super::msg::QRPoint::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        hr_points: msg.hr_points
          .into_iter()
          .map(|elem| super::msg::HRPoint::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        paths: msg.paths
          .into_iter()
          .map(|elem| super::msg::Path::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        regions: msg.regions
          .into_iter()
          .map(|elem| super::msg::Region::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        map_id: msg.map_id,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      code: msg.code,
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        map_info: nav_msgs::msg::MapMetaData::into_rmw_message(std::borrow::Cow::Borrowed(&msg.map_info)).into_owned(),
      map_version: msg.map_version,
        map_path: msg.map_path.as_str().into(),
        data: msg.data.as_slice().into(),
        navi_points: msg.navi_points
          .iter()
          .map(|elem| super::msg::NaviPoint::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        qr_points: msg.qr_points
          .iter()
          .map(|elem| super::msg::QRPoint::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        hr_points: msg.hr_points
          .iter()
          .map(|elem| super::msg::HRPoint::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        paths: msg.paths
          .iter()
          .map(|elem| super::msg::Path::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        regions: msg.regions
          .iter()
          .map(|elem| super::msg::Region::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      map_id: msg.map_id,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      code: msg.code,
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      map_info: nav_msgs::msg::MapMetaData::from_rmw_message(msg.map_info),
      map_version: msg.map_version,
      map_path: msg.map_path.to_string(),
      data: msg.data.into(),
      navi_points: msg.navi_points
          .into_iter()
          .map(super::msg::NaviPoint::from_rmw_message)
          .collect(),
      qr_points: msg.qr_points
          .into_iter()
          .map(super::msg::QRPoint::from_rmw_message)
          .collect(),
      hr_points: msg.hr_points
          .into_iter()
          .map(super::msg::HRPoint::from_rmw_message)
          .collect(),
      paths: msg.paths
          .into_iter()
          .map(super::msg::Path::from_rmw_message)
          .collect(),
      regions: msg.regions
          .into_iter()
          .map(super::msg::Region::from_rmw_message)
          .collect(),
      map_id: msg.map_id,
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetSystemState_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetSystemState_Request {
    /// --------------------------------------------------------------------------------------------------------------
    /// 获取系统状态
    /// --------------------------------------------------------------------------------------------------------------
    /// ----------------------------------------------------
    /// 请求头
    pub header: super::msg::CommonRequest,

}



impl Default for GetSystemState_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetSystemState_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetSystemState_Request {
  type RmwMsg = super::srv::rmw::GetSystemState_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonRequest::from_rmw_message(msg.header),
    }
  }
}


// Corresponds to aimdk_msgs__srv__GetSystemState_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetSystemState_Response {
    /// ---------------------------------------------------- resp
    /// 响应头
    pub header: super::msg::CommonResponse,

    /// -----------------------------------------------------
    /// 当前系统状态名
    pub cur_state: std::string::String,

    /// ----------------------------------------------------
    /// 系统当前情况
    pub curr_status: super::msg::SystemStatus,

}



impl Default for GetSystemState_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetSystemState_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetSystemState_Response {
  type RmwMsg = super::srv::rmw::GetSystemState_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        cur_state: msg.cur_state.as_str().into(),
        curr_status: super::msg::SystemStatus::into_rmw_message(std::borrow::Cow::Owned(msg.curr_status)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        cur_state: msg.cur_state.as_str().into(),
        curr_status: super::msg::SystemStatus::into_rmw_message(std::borrow::Cow::Borrowed(&msg.curr_status)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonResponse::from_rmw_message(msg.header),
      cur_state: msg.cur_state.to_string(),
      curr_status: super::msg::SystemStatus::from_rmw_message(msg.curr_status),
    }
  }
}


// Corresponds to aimdk_msgs__srv__MigrateSystemState_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MigrateSystemState_Request {
    /// --------------------------------------------------------------------------------------------------------------
    /// 设置系统状态
    /// --------------------------------------------------------------------------------------------------------------
    /// ----------------------------------------------------
    /// 请求头
    pub header: super::msg::CommonRequest,

    /// ----------------------------------------------------
    ///  请求切换的系统状态
    pub state: std::string::String,

}



impl Default for MigrateSystemState_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::MigrateSystemState_Request::default())
  }
}

impl rosidl_runtime_rs::Message for MigrateSystemState_Request {
  type RmwMsg = super::srv::rmw::MigrateSystemState_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        state: msg.state.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonRequest::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        state: msg.state.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonRequest::from_rmw_message(msg.header),
      state: msg.state.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__srv__MigrateSystemState_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MigrateSystemState_Response {
    /// ---------------------------------------------------- resp
    /// 响应头
    pub header: super::msg::CommonResponse,

}



impl Default for MigrateSystemState_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::MigrateSystemState_Response::default())
  }
}

impl rosidl_runtime_rs::Message for MigrateSystemState_Response {
  type RmwMsg = super::srv::rmw::MigrateSystemState_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::CommonResponse::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::CommonResponse::from_rmw_message(msg.header),
    }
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


