#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



// Corresponds to aimdk_msgs__msg__CurrentVersion
/// ------------------------------------------------------------------------------------
/// 机上资源的当前版本的数据类型定义
/// ------------------------------------------------------------------------------------
/// 资源版本号

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CurrentVersion {

    // This member is not documented.
    #[allow(missing_docs)]
    pub version: std::string::String,

    /// 资源名称
    pub name: std::string::String,

    /// 资源路径
    pub files: Vec<std::string::String>,

    /// 资源下载时间
    pub download_timestamp_seconds: u64,

}



impl Default for CurrentVersion {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::CurrentVersion::default())
  }
}

impl rosidl_runtime_rs::Message for CurrentVersion {
  type RmwMsg = super::msg::rmw::CurrentVersion;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        version: msg.version.as_str().into(),
        name: msg.name.as_str().into(),
        files: msg.files
          .into_iter()
          .map(|elem| elem.as_str().into())
          .collect(),
        download_timestamp_seconds: msg.download_timestamp_seconds,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        version: msg.version.as_str().into(),
        name: msg.name.as_str().into(),
        files: msg.files
          .iter()
          .map(|elem| elem.as_str().into())
          .collect(),
      download_timestamp_seconds: msg.download_timestamp_seconds,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      version: msg.version.to_string(),
      name: msg.name.to_string(),
      files: msg.files
          .into_iter()
          .map(|elem| elem.to_string())
          .collect(),
      download_timestamp_seconds: msg.download_timestamp_seconds,
    }
  }
}


// Corresponds to aimdk_msgs__msg__RobotResource
/// ------------------------------------------------------------------------------------
/// 机上资源的数据结构
/// ------------------------------------------------------------------------------------
/// 资源key

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RobotResource {

    // This member is not documented.
    #[allow(missing_docs)]
    pub resource_key: std::string::String,

    /// 当前资源版本
    pub current_version: super::msg::CurrentVersion,

}



impl Default for RobotResource {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::RobotResource::default())
  }
}

impl rosidl_runtime_rs::Message for RobotResource {
  type RmwMsg = super::msg::rmw::RobotResource;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        resource_key: msg.resource_key.as_str().into(),
        current_version: super::msg::CurrentVersion::into_rmw_message(std::borrow::Cow::Owned(msg.current_version)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        resource_key: msg.resource_key.as_str().into(),
        current_version: super::msg::CurrentVersion::into_rmw_message(std::borrow::Cow::Borrowed(&msg.current_version)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      resource_key: msg.resource_key.to_string(),
      current_version: super::msg::CurrentVersion::from_rmw_message(msg.current_version),
    }
  }
}


// Corresponds to aimdk_msgs__msg__SlaveDevice
/// ------------------------------------------------------------------------------------
/// 群控从节点ip
/// ------------------------------------------------------------------------------------

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SlaveDevice {

    // This member is not documented.
    #[allow(missing_docs)]
    pub ip: std::string::String,

}



impl Default for SlaveDevice {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::SlaveDevice::default())
  }
}

impl rosidl_runtime_rs::Message for SlaveDevice {
  type RmwMsg = super::msg::rmw::SlaveDevice;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        ip: msg.ip.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        ip: msg.ip.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      ip: msg.ip.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__QRCode
/// --------------------------------------------------------------------------------------------------------------
/// 二维码的数据结构
/// --------------------------------------------------------------------------------------------------------------

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct QRCode {
    /// -------------------------------------------------------------
    /// 二维码值
    pub code: i32,

    /// -------------------------------------------------------------
    /// 二维码位姿
    pub pose: geometry_msgs::msg::Pose,

}



impl Default for QRCode {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::QRCode::default())
  }
}

impl rosidl_runtime_rs::Message for QRCode {
  type RmwMsg = super::msg::rmw::QRCode;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        code: msg.code,
        pose: geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Owned(msg.pose)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      code: msg.code,
        pose: geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Borrowed(&msg.pose)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      code: msg.code,
      pose: geometry_msgs::msg::Pose::from_rmw_message(msg.pose),
    }
  }
}


// Corresponds to aimdk_msgs__msg__CommonRequest
/// 请求头

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CommonRequest {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::RequestHeader,

}



impl Default for CommonRequest {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::CommonRequest::default())
  }
}

impl rosidl_runtime_rs::Message for CommonRequest {
  type RmwMsg = super::msg::rmw::CommonRequest;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::RequestHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::RequestHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::RequestHeader::from_rmw_message(msg.header),
    }
  }
}


// Corresponds to aimdk_msgs__msg__CommonResponse
/// 响应头

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CommonResponse {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::ResponseHeader,

    /// 响应状态码
    pub status: super::msg::CommonState,

    /// 响应消息
    pub message: std::string::String,

}



impl Default for CommonResponse {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::CommonResponse::default())
  }
}

impl rosidl_runtime_rs::Message for CommonResponse {
  type RmwMsg = super::msg::rmw::CommonResponse;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::ResponseHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        status: super::msg::CommonState::into_rmw_message(std::borrow::Cow::Owned(msg.status)).into_owned(),
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::ResponseHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        status: super::msg::CommonState::into_rmw_message(std::borrow::Cow::Borrowed(&msg.status)).into_owned(),
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::ResponseHeader::from_rmw_message(msg.header),
      status: super::msg::CommonState::from_rmw_message(msg.status),
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__CommonState

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::CommonState::default())
  }
}

impl rosidl_runtime_rs::Message for CommonState {
  type RmwMsg = super::msg::rmw::CommonState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__CommonTaskRequest
/// 请求头

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CommonTaskRequest {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::RequestHeader,

    /// 任务ID
    pub task_id: u64,

}



impl Default for CommonTaskRequest {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::CommonTaskRequest::default())
  }
}

impl rosidl_runtime_rs::Message for CommonTaskRequest {
  type RmwMsg = super::msg::rmw::CommonTaskRequest;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::RequestHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        task_id: msg.task_id,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::RequestHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      task_id: msg.task_id,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::RequestHeader::from_rmw_message(msg.header),
      task_id: msg.task_id,
    }
  }
}


// Corresponds to aimdk_msgs__msg__CommonTaskResponse
/// 响应头

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CommonTaskResponse {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::ResponseHeader,

    /// 任务ID
    pub task_id: u64,

    /// 状态
    pub state: super::msg::CommonState,

}



impl Default for CommonTaskResponse {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::CommonTaskResponse::default())
  }
}

impl rosidl_runtime_rs::Message for CommonTaskResponse {
  type RmwMsg = super::msg::rmw::CommonTaskResponse;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::ResponseHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        task_id: msg.task_id,
        state: super::msg::CommonState::into_rmw_message(std::borrow::Cow::Owned(msg.state)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::ResponseHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      task_id: msg.task_id,
        state: super::msg::CommonState::into_rmw_message(std::borrow::Cow::Borrowed(&msg.state)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::ResponseHeader::from_rmw_message(msg.header),
      task_id: msg.task_id,
      state: super::msg::CommonState::from_rmw_message(msg.state),
    }
  }
}


// Corresponds to aimdk_msgs__msg__MessageHeader
/// World time stamp, which is expressed as seconds and nanoseconds.

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MessageHeader {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::Time,

    /// Transform frame with which this data is associated.
    pub frame_id: std::string::String,

    /// Message's consecutively increasing ID
    pub sequence: u32,

    /// Time of receive data, Measurement time stamp, which is expressed as seconds and nanoseconds.
    pub meas_stamp: builtin_interfaces::msg::Time,

}



impl Default for MessageHeader {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::MessageHeader::default())
  }
}

impl rosidl_runtime_rs::Message for MessageHeader {
  type RmwMsg = super::msg::rmw::MessageHeader;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Owned(msg.stamp)).into_owned(),
        frame_id: msg.frame_id.as_str().into(),
        sequence: msg.sequence,
        meas_stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Owned(msg.meas_stamp)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Borrowed(&msg.stamp)).into_owned(),
        frame_id: msg.frame_id.as_str().into(),
      sequence: msg.sequence,
        meas_stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Borrowed(&msg.meas_stamp)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      stamp: builtin_interfaces::msg::Time::from_rmw_message(msg.stamp),
      frame_id: msg.frame_id.to_string(),
      sequence: msg.sequence,
      meas_stamp: builtin_interfaces::msg::Time::from_rmw_message(msg.meas_stamp),
    }
  }
}


// Corresponds to aimdk_msgs__msg__RequestHeader
/// World time stamp, which is expressed as seconds and nanoseconds.

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RequestHeader {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::Time,

}



impl Default for RequestHeader {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::RequestHeader::default())
  }
}

impl rosidl_runtime_rs::Message for RequestHeader {
  type RmwMsg = super::msg::rmw::RequestHeader;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Owned(msg.stamp)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Borrowed(&msg.stamp)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      stamp: builtin_interfaces::msg::Time::from_rmw_message(msg.stamp),
    }
  }
}


// Corresponds to aimdk_msgs__msg__ResponseHeader
/// World time stamp, which is expressed as seconds and nanoseconds.

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ResponseHeader {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::Time,

    /// Return code, 0 for success, others for failure.
    pub code: i64,

}



impl Default for ResponseHeader {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ResponseHeader::default())
  }
}

impl rosidl_runtime_rs::Message for ResponseHeader {
  type RmwMsg = super::msg::rmw::ResponseHeader;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Owned(msg.stamp)).into_owned(),
        code: msg.code,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Borrowed(&msg.stamp)).into_owned(),
      code: msg.code,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      stamp: builtin_interfaces::msg::Time::from_rmw_message(msg.stamp),
      code: msg.code,
    }
  }
}


// Corresponds to aimdk_msgs__msg__FaceEmojiStatus
/// Header 包含时间辍, trace_id、domain

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct FaceEmojiStatus {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,

    /// 表情文件的路径
    pub e_path: std::string::String,

    /// 当前一组表情的路径列表
    pub e_path_list: Vec<std::string::String>,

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
    pub trace_id: std::string::String,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::FaceEmojiStatus::default())
  }
}

impl rosidl_runtime_rs::Message for FaceEmojiStatus {
  type RmwMsg = super::msg::rmw::FaceEmojiStatus;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        e_path: msg.e_path.as_str().into(),
        e_path_list: msg.e_path_list
          .into_iter()
          .map(|elem| elem.as_str().into())
          .collect(),
        e_id: msg.e_id,
        mode: msg.mode,
        priority: msg.priority,
        status: msg.status,
        time_to_end_ms: msg.time_to_end_ms,
        display_type: msg.display_type,
        trace_id: msg.trace_id.as_str().into(),
        error_code: msg.error_code,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        e_path: msg.e_path.as_str().into(),
        e_path_list: msg.e_path_list
          .iter()
          .map(|elem| elem.as_str().into())
          .collect(),
      e_id: msg.e_id,
      mode: msg.mode,
      priority: msg.priority,
      status: msg.status,
      time_to_end_ms: msg.time_to_end_ms,
      display_type: msg.display_type,
        trace_id: msg.trace_id.as_str().into(),
      error_code: msg.error_code,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      e_path: msg.e_path.to_string(),
      e_path_list: msg.e_path_list
          .into_iter()
          .map(|elem| elem.to_string())
          .collect(),
      e_id: msg.e_id,
      mode: msg.mode,
      priority: msg.priority,
      status: msg.status,
      time_to_end_ms: msg.time_to_end_ms,
      display_type: msg.display_type,
      trace_id: msg.trace_id.to_string(),
      error_code: msg.error_code,
    }
  }
}


// Corresponds to aimdk_msgs__msg__AudioCapture
/// 必要项，时间戳

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AudioCapture {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamps: builtin_interfaces::msg::Time,

    /// 必要项，麦克风通道数
    pub mic_channels: u8,

    /// 必要项，回采信号通道数
    pub ref_channels: u8,

    /// 必要项，音频格式
    pub info: super::msg::AudioInfo,

    /// 必要项，音频数据
    pub data: super::msg::AudioData,

    /// 可选项，标识发送方来源
    pub pkg_name: std::string::String,

}



impl Default for AudioCapture {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::AudioCapture::default())
  }
}

impl rosidl_runtime_rs::Message for AudioCapture {
  type RmwMsg = super::msg::rmw::AudioCapture;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamps: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Owned(msg.stamps)).into_owned(),
        mic_channels: msg.mic_channels,
        ref_channels: msg.ref_channels,
        info: super::msg::AudioInfo::into_rmw_message(std::borrow::Cow::Owned(msg.info)).into_owned(),
        data: super::msg::AudioData::into_rmw_message(std::borrow::Cow::Owned(msg.data)).into_owned(),
        pkg_name: msg.pkg_name.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamps: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Borrowed(&msg.stamps)).into_owned(),
      mic_channels: msg.mic_channels,
      ref_channels: msg.ref_channels,
        info: super::msg::AudioInfo::into_rmw_message(std::borrow::Cow::Borrowed(&msg.info)).into_owned(),
        data: super::msg::AudioData::into_rmw_message(std::borrow::Cow::Borrowed(&msg.data)).into_owned(),
        pkg_name: msg.pkg_name.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      stamps: builtin_interfaces::msg::Time::from_rmw_message(msg.stamps),
      mic_channels: msg.mic_channels,
      ref_channels: msg.ref_channels,
      info: super::msg::AudioInfo::from_rmw_message(msg.info),
      data: super::msg::AudioData::from_rmw_message(msg.data),
      pkg_name: msg.pkg_name.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__AudioData
/// 音频数据

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AudioData {

    // This member is not documented.
    #[allow(missing_docs)]
    pub data: Vec<u8>,

}



impl Default for AudioData {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::AudioData::default())
  }
}

impl rosidl_runtime_rs::Message for AudioData {
  type RmwMsg = super::msg::rmw::AudioData;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        data: msg.data.as_slice().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        data: msg.data.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      data: msg.data.into(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__AudioFile
/// 必要项，标识调用方来源

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AudioFile {

    // This member is not documented.
    #[allow(missing_docs)]
    pub pkg_name: std::string::String,

    /// 必要项，文件名
    pub file_name: std::string::String,

    /// 必要项，不设置时使用系统默认路径
    pub file_path: std::string::String,

    /// pcm格式必要项，wav格式可选项，音频格式
    pub info: super::msg::AudioInfo,

    /// 必要项，优先级(1~10, 默认6)
    pub priority: u32,

    /// 可选项，(1~100) priority + priority_weight% is final priority
    pub priority_weight: u32,

}



impl Default for AudioFile {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::AudioFile::default())
  }
}

impl rosidl_runtime_rs::Message for AudioFile {
  type RmwMsg = super::msg::rmw::AudioFile;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pkg_name: msg.pkg_name.as_str().into(),
        file_name: msg.file_name.as_str().into(),
        file_path: msg.file_path.as_str().into(),
        info: super::msg::AudioInfo::into_rmw_message(std::borrow::Cow::Owned(msg.info)).into_owned(),
        priority: msg.priority,
        priority_weight: msg.priority_weight,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pkg_name: msg.pkg_name.as_str().into(),
        file_name: msg.file_name.as_str().into(),
        file_path: msg.file_path.as_str().into(),
        info: super::msg::AudioInfo::into_rmw_message(std::borrow::Cow::Borrowed(&msg.info)).into_owned(),
      priority: msg.priority,
      priority_weight: msg.priority_weight,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      pkg_name: msg.pkg_name.to_string(),
      file_name: msg.file_name.to_string(),
      file_path: msg.file_path.to_string(),
      info: super::msg::AudioInfo::from_rmw_message(msg.info),
      priority: msg.priority,
      priority_weight: msg.priority_weight,
    }
  }
}


// Corresponds to aimdk_msgs__msg__AudioInfo
/// 必要项，通道数

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    pub sample_format: std::string::String,

    /// 可选项，Audio coding format (e.g. pcm, wave, opus)
    pub coding_format: std::string::String,

}



impl Default for AudioInfo {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::AudioInfo::default())
  }
}

impl rosidl_runtime_rs::Message for AudioInfo {
  type RmwMsg = super::msg::rmw::AudioInfo;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        channels: msg.channels,
        sample_rate: msg.sample_rate,
        size: msg.size,
        sample_format: msg.sample_format.as_str().into(),
        coding_format: msg.coding_format.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      channels: msg.channels,
      sample_rate: msg.sample_rate,
      size: msg.size,
        sample_format: msg.sample_format.as_str().into(),
        coding_format: msg.coding_format.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      channels: msg.channels,
      sample_rate: msg.sample_rate,
      size: msg.size,
      sample_format: msg.sample_format.to_string(),
      coding_format: msg.coding_format.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__AudioPlayback
/// 必要项，时间戳

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AudioPlayback {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamps: builtin_interfaces::msg::Time,

    /// 必要项，音频格式
    pub info: super::msg::AudioInfo,

    /// 必要项，音频数据
    pub data: super::msg::AudioData,

    /// 必要项，标识发送方来源
    pub pkg_name: std::string::String,

    /// 可选项，token_id有变化时会清理播放缓存（用于打断当前播放）
    pub token_id: std::string::String,

}



impl Default for AudioPlayback {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::AudioPlayback::default())
  }
}

impl rosidl_runtime_rs::Message for AudioPlayback {
  type RmwMsg = super::msg::rmw::AudioPlayback;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamps: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Owned(msg.stamps)).into_owned(),
        info: super::msg::AudioInfo::into_rmw_message(std::borrow::Cow::Owned(msg.info)).into_owned(),
        data: super::msg::AudioData::into_rmw_message(std::borrow::Cow::Owned(msg.data)).into_owned(),
        pkg_name: msg.pkg_name.as_str().into(),
        token_id: msg.token_id.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamps: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Borrowed(&msg.stamps)).into_owned(),
        info: super::msg::AudioInfo::into_rmw_message(std::borrow::Cow::Borrowed(&msg.info)).into_owned(),
        data: super::msg::AudioData::into_rmw_message(std::borrow::Cow::Borrowed(&msg.data)).into_owned(),
        pkg_name: msg.pkg_name.as_str().into(),
        token_id: msg.token_id.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      stamps: builtin_interfaces::msg::Time::from_rmw_message(msg.stamps),
      info: super::msg::AudioInfo::from_rmw_message(msg.info),
      data: super::msg::AudioData::from_rmw_message(msg.data),
      pkg_name: msg.pkg_name.to_string(),
      token_id: msg.token_id.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__FocusRequester
/// 必要项，标识调用方来源

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct FocusRequester {

    // This member is not documented.
    #[allow(missing_docs)]
    pub pkg_name: std::string::String,

    /// 必要项，优先级(1~10, 默认6)
    pub priority: u32,

    /// 可选项，(1~100) priority + priority_weight% is final priority
    pub priority_weight: u32,

}



impl Default for FocusRequester {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::FocusRequester::default())
  }
}

impl rosidl_runtime_rs::Message for FocusRequester {
  type RmwMsg = super::msg::rmw::FocusRequester;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pkg_name: msg.pkg_name.as_str().into(),
        priority: msg.priority,
        priority_weight: msg.priority_weight,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pkg_name: msg.pkg_name.as_str().into(),
      priority: msg.priority,
      priority_weight: msg.priority_weight,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      pkg_name: msg.pkg_name.to_string(),
      priority: msg.priority,
      priority_weight: msg.priority_weight,
    }
  }
}


// Corresponds to aimdk_msgs__msg__FocusResponse
/// 必要项，标识调用方来源

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct FocusResponse {

    // This member is not documented.
    #[allow(missing_docs)]
    pub pkg_name: std::string::String,

    /// 必要项，焦点结果
    /// true: 获取到焦点
    /// false: 丢失焦点
    pub focus_gain: bool,

}



impl Default for FocusResponse {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::FocusResponse::default())
  }
}

impl rosidl_runtime_rs::Message for FocusResponse {
  type RmwMsg = super::msg::rmw::FocusResponse;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pkg_name: msg.pkg_name.as_str().into(),
        focus_gain: msg.focus_gain,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pkg_name: msg.pkg_name.as_str().into(),
      focus_gain: msg.focus_gain,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      pkg_name: msg.pkg_name.to_string(),
      focus_gain: msg.focus_gain,
    }
  }
}


// Corresponds to aimdk_msgs__msg__PlayStateChange
/// 播放来源

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayStateChange {

    // This member is not documented.
    #[allow(missing_docs)]
    pub pkg_name: std::string::String,

    /// 播放状态
    pub state: super::msg::PlayStateType,

}



impl Default for PlayStateChange {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::PlayStateChange::default())
  }
}

impl rosidl_runtime_rs::Message for PlayStateChange {
  type RmwMsg = super::msg::rmw::PlayStateChange;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pkg_name: msg.pkg_name.as_str().into(),
        state: super::msg::PlayStateType::into_rmw_message(std::borrow::Cow::Owned(msg.state)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pkg_name: msg.pkg_name.as_str().into(),
        state: super::msg::PlayStateType::into_rmw_message(std::borrow::Cow::Borrowed(&msg.state)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      pkg_name: msg.pkg_name.to_string(),
      state: super::msg::PlayStateType::from_rmw_message(msg.state),
    }
  }
}


// Corresponds to aimdk_msgs__msg__PlayStateType

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::PlayStateType::default())
  }
}

impl rosidl_runtime_rs::Message for PlayStateType {
  type RmwMsg = super::msg::rmw::PlayStateType;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__DomainErrorState

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::DomainErrorState::default())
  }
}

impl rosidl_runtime_rs::Message for DomainErrorState {
  type RmwMsg = super::msg::rmw::DomainErrorState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__HandCommand

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct HandCommand {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: std::string::String,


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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::HandCommand::default())
  }
}

impl rosidl_runtime_rs::Message for HandCommand {
  type RmwMsg = super::msg::rmw::HandCommand;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
        position: msg.position,
        velocity: msg.velocity,
        acceleration: msg.acceleration,
        deceleration: msg.deceleration,
        effort: msg.effort,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
      position: msg.position,
      velocity: msg.velocity,
      acceleration: msg.acceleration,
      deceleration: msg.deceleration,
      effort: msg.effort,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      name: msg.name.to_string(),
      position: msg.position,
      velocity: msg.velocity,
      acceleration: msg.acceleration,
      deceleration: msg.deceleration,
      effort: msg.effort,
    }
  }
}


// Corresponds to aimdk_msgs__msg__HandCommandArray

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct HandCommandArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub left_hand_type: super::msg::HandType,


    // This member is not documented.
    #[allow(missing_docs)]
    pub left_hands: Vec<super::msg::HandCommand>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right_hand_type: super::msg::HandType,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right_hands: Vec<super::msg::HandCommand>,

}



impl Default for HandCommandArray {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::HandCommandArray::default())
  }
}

impl rosidl_runtime_rs::Message for HandCommandArray {
  type RmwMsg = super::msg::rmw::HandCommandArray;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        left_hand_type: super::msg::HandType::into_rmw_message(std::borrow::Cow::Owned(msg.left_hand_type)).into_owned(),
        left_hands: msg.left_hands
          .into_iter()
          .map(|elem| super::msg::HandCommand::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        right_hand_type: super::msg::HandType::into_rmw_message(std::borrow::Cow::Owned(msg.right_hand_type)).into_owned(),
        right_hands: msg.right_hands
          .into_iter()
          .map(|elem| super::msg::HandCommand::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        left_hand_type: super::msg::HandType::into_rmw_message(std::borrow::Cow::Borrowed(&msg.left_hand_type)).into_owned(),
        left_hands: msg.left_hands
          .iter()
          .map(|elem| super::msg::HandCommand::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        right_hand_type: super::msg::HandType::into_rmw_message(std::borrow::Cow::Borrowed(&msg.right_hand_type)).into_owned(),
        right_hands: msg.right_hands
          .iter()
          .map(|elem| super::msg::HandCommand::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      left_hand_type: super::msg::HandType::from_rmw_message(msg.left_hand_type),
      left_hands: msg.left_hands
          .into_iter()
          .map(super::msg::HandCommand::from_rmw_message)
          .collect(),
      right_hand_type: super::msg::HandType::from_rmw_message(msg.right_hand_type),
      right_hands: msg.right_hands
          .into_iter()
          .map(super::msg::HandCommand::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__HandState

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct HandState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: std::string::String,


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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::HandState::default())
  }
}

impl rosidl_runtime_rs::Message for HandState {
  type RmwMsg = super::msg::rmw::HandState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
        position: msg.position,
        velocity: msg.velocity,
        effort: msg.effort,
        state: msg.state,
        faultcode: msg.faultcode,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
      position: msg.position,
      velocity: msg.velocity,
      effort: msg.effort,
      state: msg.state,
      faultcode: msg.faultcode,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      name: msg.name.to_string(),
      position: msg.position,
      velocity: msg.velocity,
      effort: msg.effort,
      state: msg.state,
      faultcode: msg.faultcode,
    }
  }
}


// Corresponds to aimdk_msgs__msg__HandStateArray

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct HandStateArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub left_hand_type: super::msg::HandType,


    // This member is not documented.
    #[allow(missing_docs)]
    pub left_hands: Vec<super::msg::HandState>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub left_touch_sensors: super::msg::HandTouchSensorData,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right_hand_type: super::msg::HandType,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right_hands: Vec<super::msg::HandState>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub right_touch_sensors: super::msg::HandTouchSensorData,

}



impl Default for HandStateArray {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::HandStateArray::default())
  }
}

impl rosidl_runtime_rs::Message for HandStateArray {
  type RmwMsg = super::msg::rmw::HandStateArray;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        left_hand_type: super::msg::HandType::into_rmw_message(std::borrow::Cow::Owned(msg.left_hand_type)).into_owned(),
        left_hands: msg.left_hands
          .into_iter()
          .map(|elem| super::msg::HandState::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        left_touch_sensors: super::msg::HandTouchSensorData::into_rmw_message(std::borrow::Cow::Owned(msg.left_touch_sensors)).into_owned(),
        right_hand_type: super::msg::HandType::into_rmw_message(std::borrow::Cow::Owned(msg.right_hand_type)).into_owned(),
        right_hands: msg.right_hands
          .into_iter()
          .map(|elem| super::msg::HandState::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        right_touch_sensors: super::msg::HandTouchSensorData::into_rmw_message(std::borrow::Cow::Owned(msg.right_touch_sensors)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        left_hand_type: super::msg::HandType::into_rmw_message(std::borrow::Cow::Borrowed(&msg.left_hand_type)).into_owned(),
        left_hands: msg.left_hands
          .iter()
          .map(|elem| super::msg::HandState::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        left_touch_sensors: super::msg::HandTouchSensorData::into_rmw_message(std::borrow::Cow::Borrowed(&msg.left_touch_sensors)).into_owned(),
        right_hand_type: super::msg::HandType::into_rmw_message(std::borrow::Cow::Borrowed(&msg.right_hand_type)).into_owned(),
        right_hands: msg.right_hands
          .iter()
          .map(|elem| super::msg::HandState::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        right_touch_sensors: super::msg::HandTouchSensorData::into_rmw_message(std::borrow::Cow::Borrowed(&msg.right_touch_sensors)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      left_hand_type: super::msg::HandType::from_rmw_message(msg.left_hand_type),
      left_hands: msg.left_hands
          .into_iter()
          .map(super::msg::HandState::from_rmw_message)
          .collect(),
      left_touch_sensors: super::msg::HandTouchSensorData::from_rmw_message(msg.left_touch_sensors),
      right_hand_type: super::msg::HandType::from_rmw_message(msg.right_hand_type),
      right_hands: msg.right_hands
          .into_iter()
          .map(super::msg::HandState::from_rmw_message)
          .collect(),
      right_touch_sensors: super::msg::HandTouchSensorData::from_rmw_message(msg.right_touch_sensors),
    }
  }
}


// Corresponds to aimdk_msgs__msg__HandTouchSensorData
/// 手心手背的触摸传感器数据 5*5, 数组长度一般是25, 雷赛是36，但是雷赛没有手背

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::HandTouchSensorData::default())
  }
}

impl rosidl_runtime_rs::Message for HandTouchSensorData {
  type RmwMsg = super::msg::rmw::HandTouchSensorData;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        palm_touch_data: msg.palm_touch_data,
        back_of_hand_touch_data: msg.back_of_hand_touch_data,
        thumb_touch_data: msg.thumb_touch_data,
        index_finger_touch_data: msg.index_finger_touch_data,
        middle_finger_touch_data: msg.middle_finger_touch_data,
        ring_finger_touch_data: msg.ring_finger_touch_data,
        little_finger_touch_data: msg.little_finger_touch_data,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        palm_touch_data: msg.palm_touch_data,
        back_of_hand_touch_data: msg.back_of_hand_touch_data,
        thumb_touch_data: msg.thumb_touch_data,
        index_finger_touch_data: msg.index_finger_touch_data,
        middle_finger_touch_data: msg.middle_finger_touch_data,
        ring_finger_touch_data: msg.ring_finger_touch_data,
        little_finger_touch_data: msg.little_finger_touch_data,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      palm_touch_data: msg.palm_touch_data,
      back_of_hand_touch_data: msg.back_of_hand_touch_data,
      thumb_touch_data: msg.thumb_touch_data,
      index_finger_touch_data: msg.index_finger_touch_data,
      middle_finger_touch_data: msg.middle_finger_touch_data,
      ring_finger_touch_data: msg.ring_finger_touch_data,
      little_finger_touch_data: msg.little_finger_touch_data,
    }
  }
}


// Corresponds to aimdk_msgs__msg__HandType

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::HandType::default())
  }
}

impl rosidl_runtime_rs::Message for HandType {
  type RmwMsg = super::msg::rmw::HandType;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__JointCommand

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointCommand {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: std::string::String,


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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::JointCommand::default())
  }
}

impl rosidl_runtime_rs::Message for JointCommand {
  type RmwMsg = super::msg::rmw::JointCommand;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
        position: msg.position,
        velocity: msg.velocity,
        effort: msg.effort,
        stiffness: msg.stiffness,
        damping: msg.damping,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
      position: msg.position,
      velocity: msg.velocity,
      effort: msg.effort,
      stiffness: msg.stiffness,
      damping: msg.damping,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      name: msg.name.to_string(),
      position: msg.position,
      velocity: msg.velocity,
      effort: msg.effort,
      stiffness: msg.stiffness,
      damping: msg.damping,
    }
  }
}


// Corresponds to aimdk_msgs__msg__JointCommandArray

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointCommandArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub joints: Vec<super::msg::JointCommand>,

}



impl Default for JointCommandArray {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::JointCommandArray::default())
  }
}

impl rosidl_runtime_rs::Message for JointCommandArray {
  type RmwMsg = super::msg::rmw::JointCommandArray;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        joints: msg.joints
          .into_iter()
          .map(|elem| super::msg::JointCommand::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        joints: msg.joints
          .iter()
          .map(|elem| super::msg::JointCommand::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      joints: msg.joints
          .into_iter()
          .map(super::msg::JointCommand::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__JointState

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: std::string::String,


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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::JointState::default())
  }
}

impl rosidl_runtime_rs::Message for JointState {
  type RmwMsg = super::msg::rmw::JointState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
        position: msg.position,
        velocity: msg.velocity,
        effort: msg.effort,
        error_code: msg.error_code,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
      position: msg.position,
      velocity: msg.velocity,
      effort: msg.effort,
      error_code: msg.error_code,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      name: msg.name.to_string(),
      position: msg.position,
      velocity: msg.velocity,
      effort: msg.effort,
      error_code: msg.error_code,
    }
  }
}


// Corresponds to aimdk_msgs__msg__JointStateArray

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointStateArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub state: super::msg::DomainErrorState,


    // This member is not documented.
    #[allow(missing_docs)]
    pub joints: Vec<super::msg::JointState>,

}



impl Default for JointStateArray {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::JointStateArray::default())
  }
}

impl rosidl_runtime_rs::Message for JointStateArray {
  type RmwMsg = super::msg::rmw::JointStateArray;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        state: super::msg::DomainErrorState::into_rmw_message(std::borrow::Cow::Owned(msg.state)).into_owned(),
        joints: msg.joints
          .into_iter()
          .map(|elem| super::msg::JointState::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        state: super::msg::DomainErrorState::into_rmw_message(std::borrow::Cow::Borrowed(&msg.state)).into_owned(),
        joints: msg.joints
          .iter()
          .map(|elem| super::msg::JointState::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      state: super::msg::DomainErrorState::from_rmw_message(msg.state),
      joints: msg.joints
          .into_iter()
          .map(super::msg::JointState::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__PmuLedState
/// PMU LedStrip 状态

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PmuLedState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::PmuLedState::default())
  }
}

impl rosidl_runtime_rs::Message for PmuLedState {
  type RmwMsg = super::msg::rmw::PmuLedState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        trace_id: msg.trace_id.as_str().into(),
        led_strip_mode: msg.led_strip_mode,
        r: msg.r,
        g: msg.g,
        b: msg.b,
        priority: msg.priority,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        trace_id: msg.trace_id.as_str().into(),
      led_strip_mode: msg.led_strip_mode,
      r: msg.r,
      g: msg.g,
      b: msg.b,
      priority: msg.priority,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      trace_id: msg.trace_id.to_string(),
      led_strip_mode: msg.led_strip_mode,
      r: msg.r,
      g: msg.g,
      b: msg.b,
      priority: msg.priority,
    }
  }
}


// Corresponds to aimdk_msgs__msg__PmuState
/// -------------- pmu -------------- #
/// 版本信息

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PmuState {
    /// 软件版本
    pub pmu_software_version: std::string::String,

    /// 硬件版本
    pub pmu_hardware_version: std::string::String,

    /// 协议版本
    pub pmu_protocol_version: std::string::String,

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
    pub bms_manufacturer: std::string::String,

    /// 序列号
    pub bms_serial_number: std::string::String,

    /// 硬件版本
    pub bms_hardware_version: std::string::String,

    /// 软件版本
    pub bms_software_version: std::string::String,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::PmuState::default())
  }
}

impl rosidl_runtime_rs::Message for PmuState {
  type RmwMsg = super::msg::rmw::PmuState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pmu_software_version: msg.pmu_software_version.as_str().into(),
        pmu_hardware_version: msg.pmu_hardware_version.as_str().into(),
        pmu_protocol_version: msg.pmu_protocol_version.as_str().into(),
        pmu_bool_status: msg.pmu_bool_status,
        head_power_current: msg.head_power_current,
        output_48v_current: msg.output_48v_current,
        rk3588_current: msg.rk3588_current,
        output_12v_current: msg.output_12v_current,
        bus_48v_current: msg.bus_48v_current,
        orin_current: msg.orin_current,
        bus_48v_pmos_voltage: msg.bus_48v_pmos_voltage,
        battery_voltage: msg.battery_voltage,
        fan_voltage: msg.fan_voltage,
        output_12v_voltage: msg.output_12v_voltage,
        output_48v_voltage: msg.output_48v_voltage,
        bus_48v_voltage: msg.bus_48v_voltage,
        head_power_voltage: msg.head_power_voltage,
        orin_voltage: msg.orin_voltage,
        rk3588_voltage: msg.rk3588_voltage,
        fan_speed: msg.fan_speed,
        fan_pecentage: msg.fan_pecentage,
        pmu_temperature: msg.pmu_temperature,
        bms_manufacturer: msg.bms_manufacturer.as_str().into(),
        bms_serial_number: msg.bms_serial_number.as_str().into(),
        bms_hardware_version: msg.bms_hardware_version.as_str().into(),
        bms_software_version: msg.bms_software_version.as_str().into(),
        bms_status_bits: msg.bms_status_bits,
        battery_balance_line_resistance: msg.battery_balance_line_resistance,
        battery_pack_voltage: msg.battery_pack_voltage,
        battery_current: msg.battery_current,
        battery_output_power: msg.battery_output_power,
        battery_temperature: msg.battery_temperature,
        battery_remaining_capacity: msg.battery_remaining_capacity,
        battery_remaining_capacity_percentage: msg.battery_remaining_capacity_percentage,
        battery_cycle_count: msg.battery_cycle_count,
        battery_cycle_total_capacity: msg.battery_cycle_total_capacity,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pmu_software_version: msg.pmu_software_version.as_str().into(),
        pmu_hardware_version: msg.pmu_hardware_version.as_str().into(),
        pmu_protocol_version: msg.pmu_protocol_version.as_str().into(),
      pmu_bool_status: msg.pmu_bool_status,
      head_power_current: msg.head_power_current,
      output_48v_current: msg.output_48v_current,
      rk3588_current: msg.rk3588_current,
      output_12v_current: msg.output_12v_current,
      bus_48v_current: msg.bus_48v_current,
      orin_current: msg.orin_current,
      bus_48v_pmos_voltage: msg.bus_48v_pmos_voltage,
      battery_voltage: msg.battery_voltage,
      fan_voltage: msg.fan_voltage,
      output_12v_voltage: msg.output_12v_voltage,
      output_48v_voltage: msg.output_48v_voltage,
      bus_48v_voltage: msg.bus_48v_voltage,
      head_power_voltage: msg.head_power_voltage,
      orin_voltage: msg.orin_voltage,
      rk3588_voltage: msg.rk3588_voltage,
      fan_speed: msg.fan_speed,
      fan_pecentage: msg.fan_pecentage,
      pmu_temperature: msg.pmu_temperature,
        bms_manufacturer: msg.bms_manufacturer.as_str().into(),
        bms_serial_number: msg.bms_serial_number.as_str().into(),
        bms_hardware_version: msg.bms_hardware_version.as_str().into(),
        bms_software_version: msg.bms_software_version.as_str().into(),
      bms_status_bits: msg.bms_status_bits,
      battery_balance_line_resistance: msg.battery_balance_line_resistance,
      battery_pack_voltage: msg.battery_pack_voltage,
      battery_current: msg.battery_current,
      battery_output_power: msg.battery_output_power,
      battery_temperature: msg.battery_temperature,
      battery_remaining_capacity: msg.battery_remaining_capacity,
      battery_remaining_capacity_percentage: msg.battery_remaining_capacity_percentage,
      battery_cycle_count: msg.battery_cycle_count,
      battery_cycle_total_capacity: msg.battery_cycle_total_capacity,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      pmu_software_version: msg.pmu_software_version.to_string(),
      pmu_hardware_version: msg.pmu_hardware_version.to_string(),
      pmu_protocol_version: msg.pmu_protocol_version.to_string(),
      pmu_bool_status: msg.pmu_bool_status,
      head_power_current: msg.head_power_current,
      output_48v_current: msg.output_48v_current,
      rk3588_current: msg.rk3588_current,
      output_12v_current: msg.output_12v_current,
      bus_48v_current: msg.bus_48v_current,
      orin_current: msg.orin_current,
      bus_48v_pmos_voltage: msg.bus_48v_pmos_voltage,
      battery_voltage: msg.battery_voltage,
      fan_voltage: msg.fan_voltage,
      output_12v_voltage: msg.output_12v_voltage,
      output_48v_voltage: msg.output_48v_voltage,
      bus_48v_voltage: msg.bus_48v_voltage,
      head_power_voltage: msg.head_power_voltage,
      orin_voltage: msg.orin_voltage,
      rk3588_voltage: msg.rk3588_voltage,
      fan_speed: msg.fan_speed,
      fan_pecentage: msg.fan_pecentage,
      pmu_temperature: msg.pmu_temperature,
      bms_manufacturer: msg.bms_manufacturer.to_string(),
      bms_serial_number: msg.bms_serial_number.to_string(),
      bms_hardware_version: msg.bms_hardware_version.to_string(),
      bms_software_version: msg.bms_software_version.to_string(),
      bms_status_bits: msg.bms_status_bits,
      battery_balance_line_resistance: msg.battery_balance_line_resistance,
      battery_pack_voltage: msg.battery_pack_voltage,
      battery_current: msg.battery_current,
      battery_output_power: msg.battery_output_power,
      battery_temperature: msg.battery_temperature,
      battery_remaining_capacity: msg.battery_remaining_capacity,
      battery_remaining_capacity_percentage: msg.battery_remaining_capacity_percentage,
      battery_cycle_count: msg.battery_cycle_count,
      battery_cycle_total_capacity: msg.battery_cycle_total_capacity,
    }
  }
}


// Corresponds to aimdk_msgs__msg__TouchState
/// --------------------------------------------------------------------------------------------------------------
/// 机器人触摸传感器状态
/// --------------------------------------------------------------------------------------------------------------

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct TouchState {
    /// 触摸传感器状态消息
    pub header: super::msg::MessageHeader,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::TouchState::default())
  }
}

impl rosidl_runtime_rs::Message for TouchState {
  type RmwMsg = super::msg::rmw::TouchState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        event_type: msg.event_type,
        data: msg.data,
        threshold: msg.threshold,
        is_touched: msg.is_touched,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      event_type: msg.event_type,
        data: msg.data,
        threshold: msg.threshold,
        is_touched: msg.is_touched,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      event_type: msg.event_type,
      data: msg.data,
      threshold: msg.threshold,
      is_touched: msg.is_touched,
    }
  }
}


// Corresponds to aimdk_msgs__msg__AlertCode
/// ns 时间辍,单位为纳秒

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AlertCode {

    // This member is not documented.
    #[allow(missing_docs)]
    pub timestamp: u64,

    /// 告警第一次发生的时间戳，单位为纳秒
    pub first_timestamp: u64,

    /// 告警码，字符串形式
    pub code: std::string::String,

}



impl Default for AlertCode {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::AlertCode::default())
  }
}

impl rosidl_runtime_rs::Message for AlertCode {
  type RmwMsg = super::msg::rmw::AlertCode;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        timestamp: msg.timestamp,
        first_timestamp: msg.first_timestamp,
        code: msg.code.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      timestamp: msg.timestamp,
      first_timestamp: msg.first_timestamp,
        code: msg.code.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      timestamp: msg.timestamp,
      first_timestamp: msg.first_timestamp,
      code: msg.code.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__AlertCodeArray
/// 消息头

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AlertCodeArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub list: Vec<super::msg::AlertCode>,

}



impl Default for AlertCodeArray {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::AlertCodeArray::default())
  }
}

impl rosidl_runtime_rs::Message for AlertCodeArray {
  type RmwMsg = super::msg::rmw::AlertCodeArray;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        list: msg.list
          .into_iter()
          .map(|elem| super::msg::AlertCode::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        list: msg.list
          .iter()
          .map(|elem| super::msg::AlertCode::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      list: msg.list
          .into_iter()
          .map(super::msg::AlertCode::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__DiagnosticInfo
/// ns 时间辍

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DiagnosticInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub timestamp: u64,

    /// 诊断第一次发生的时间戳，单位为纳秒
    pub first_timestamp: u64,

    /// 异常类型
    pub type_: super::msg::DiagnosticType,

    /// 模块ID
    pub module_id: u8,

    /// 模块诊断码
    pub code: u32,

    /// 模块诊断码
    pub diag_code: u64,

    /// 模块诊断信息
    pub info: std::string::String,

}



impl Default for DiagnosticInfo {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::DiagnosticInfo::default())
  }
}

impl rosidl_runtime_rs::Message for DiagnosticInfo {
  type RmwMsg = super::msg::rmw::DiagnosticInfo;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        timestamp: msg.timestamp,
        first_timestamp: msg.first_timestamp,
        type_: super::msg::DiagnosticType::into_rmw_message(std::borrow::Cow::Owned(msg.type_)).into_owned(),
        module_id: msg.module_id,
        code: msg.code,
        diag_code: msg.diag_code,
        info: msg.info.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      timestamp: msg.timestamp,
      first_timestamp: msg.first_timestamp,
        type_: super::msg::DiagnosticType::into_rmw_message(std::borrow::Cow::Borrowed(&msg.type_)).into_owned(),
      module_id: msg.module_id,
      code: msg.code,
      diag_code: msg.diag_code,
        info: msg.info.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      timestamp: msg.timestamp,
      first_timestamp: msg.first_timestamp,
      type_: super::msg::DiagnosticType::from_rmw_message(msg.type_),
      module_id: msg.module_id,
      code: msg.code,
      diag_code: msg.diag_code,
      info: msg.info.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__DiagnosticInfoArray
/// 消息头

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DiagnosticInfoArray {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub diagnostics: Vec<super::msg::DiagnosticInfo>,

}



impl Default for DiagnosticInfoArray {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::DiagnosticInfoArray::default())
  }
}

impl rosidl_runtime_rs::Message for DiagnosticInfoArray {
  type RmwMsg = super::msg::rmw::DiagnosticInfoArray;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        diagnostics: msg.diagnostics
          .into_iter()
          .map(|elem| super::msg::DiagnosticInfo::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        diagnostics: msg.diagnostics
          .iter()
          .map(|elem| super::msg::DiagnosticInfo::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      diagnostics: msg.diagnostics
          .into_iter()
          .map(super::msg::DiagnosticInfo::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__DiagnosticType

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::DiagnosticType::default())
  }
}

impl rosidl_runtime_rs::Message for DiagnosticType {
  type RmwMsg = super::msg::rmw::DiagnosticType;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__HdsEventQuery
/// 起始时间戳，单位为纳秒，0 表示不限制

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct HdsEventQuery {

    // This member is not documented.
    #[allow(missing_docs)]
    pub start_time: u64,

    /// 结束时间戳，单位为纳秒，0 表示不限制
    pub end_time: u64,

    /// 按诊断码过滤
    pub diag_codes: Vec<u64>,

    /// 按告警码过滤
    pub alert_codes: Vec<std::string::String>,

    /// 按告警部位过滤
    pub alert_locations: Vec<std::string::String>,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::HdsEventQuery::default())
  }
}

impl rosidl_runtime_rs::Message for HdsEventQuery {
  type RmwMsg = super::msg::rmw::HdsEventQuery;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        start_time: msg.start_time,
        end_time: msg.end_time,
        diag_codes: msg.diag_codes.as_slice().into(),
        alert_codes: msg.alert_codes
          .into_iter()
          .map(|elem| elem.as_str().into())
          .collect(),
        alert_locations: msg.alert_locations
          .into_iter()
          .map(|elem| elem.as_str().into())
          .collect(),
        state: msg.state,
        order_desc: msg.order_desc,
        offset: msg.offset,
        limit: msg.limit,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      start_time: msg.start_time,
      end_time: msg.end_time,
        diag_codes: msg.diag_codes.as_slice().into(),
        alert_codes: msg.alert_codes
          .iter()
          .map(|elem| elem.as_str().into())
          .collect(),
        alert_locations: msg.alert_locations
          .iter()
          .map(|elem| elem.as_str().into())
          .collect(),
      state: msg.state,
      order_desc: msg.order_desc,
      offset: msg.offset,
      limit: msg.limit,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      start_time: msg.start_time,
      end_time: msg.end_time,
      diag_codes: msg.diag_codes.into(),
      alert_codes: msg.alert_codes
          .into_iter()
          .map(|elem| elem.to_string())
          .collect(),
      alert_locations: msg.alert_locations
          .into_iter()
          .map(|elem| elem.to_string())
          .collect(),
      state: msg.state,
      order_desc: msg.order_desc,
      offset: msg.offset,
      limit: msg.limit,
    }
  }
}


// Corresponds to aimdk_msgs__msg__HdsEventRecord
/// 历史事件记录 ID

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct HdsEventRecord {

    // This member is not documented.
    #[allow(missing_docs)]
    pub id: u64,

    /// 诊断码
    pub diag_code: u64,

    /// 告警码
    pub alert_code: std::string::String,

    /// 告警部位，当前预留
    pub alert_location: std::string::String,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::HdsEventRecord::default())
  }
}

impl rosidl_runtime_rs::Message for HdsEventRecord {
  type RmwMsg = super::msg::rmw::HdsEventRecord;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        id: msg.id,
        diag_code: msg.diag_code,
        alert_code: msg.alert_code.as_str().into(),
        alert_location: msg.alert_location.as_str().into(),
        first_timestamp: msg.first_timestamp,
        last_timestamp: msg.last_timestamp,
        recover_timestamp: msg.recover_timestamp,
        duration_ns: msg.duration_ns,
        recovered: msg.recovered,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      id: msg.id,
      diag_code: msg.diag_code,
        alert_code: msg.alert_code.as_str().into(),
        alert_location: msg.alert_location.as_str().into(),
      first_timestamp: msg.first_timestamp,
      last_timestamp: msg.last_timestamp,
      recover_timestamp: msg.recover_timestamp,
      duration_ns: msg.duration_ns,
      recovered: msg.recovered,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      id: msg.id,
      diag_code: msg.diag_code,
      alert_code: msg.alert_code.to_string(),
      alert_location: msg.alert_location.to_string(),
      first_timestamp: msg.first_timestamp,
      last_timestamp: msg.last_timestamp,
      recover_timestamp: msg.recover_timestamp,
      duration_ns: msg.duration_ns,
      recovered: msg.recovered,
    }
  }
}


// Corresponds to aimdk_msgs__msg__PostProcSig
/// PostProcSig.msg
/// 诊断码和信号集合的组合

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PostProcSig {
    /// 时间戳
    pub timestamp: u64,

    /// 诊断码
    pub diag_code: u64,

    /// 信号集合
    pub sig_set: super::msg::SigSet,

}



impl Default for PostProcSig {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::PostProcSig::default())
  }
}

impl rosidl_runtime_rs::Message for PostProcSig {
  type RmwMsg = super::msg::rmw::PostProcSig;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        timestamp: msg.timestamp,
        diag_code: msg.diag_code,
        sig_set: super::msg::SigSet::into_rmw_message(std::borrow::Cow::Owned(msg.sig_set)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      timestamp: msg.timestamp,
      diag_code: msg.diag_code,
        sig_set: super::msg::SigSet::into_rmw_message(std::borrow::Cow::Borrowed(&msg.sig_set)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      timestamp: msg.timestamp,
      diag_code: msg.diag_code,
      sig_set: super::msg::SigSet::from_rmw_message(msg.sig_set),
    }
  }
}


// Corresponds to aimdk_msgs__msg__PostProcSigArray
/// PostProcSigArray.msg
/// 诊断码和信号集合的数组

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PostProcSigArray {
    /// 消息头
    pub header: super::msg::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub post_proc_sig: Vec<super::msg::PostProcSig>,

}



impl Default for PostProcSigArray {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::PostProcSigArray::default())
  }
}

impl rosidl_runtime_rs::Message for PostProcSigArray {
  type RmwMsg = super::msg::rmw::PostProcSigArray;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        post_proc_sig: msg.post_proc_sig
          .into_iter()
          .map(|elem| super::msg::PostProcSig::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        post_proc_sig: msg.post_proc_sig
          .iter()
          .map(|elem| super::msg::PostProcSig::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      post_proc_sig: msg.post_proc_sig
          .into_iter()
          .map(super::msg::PostProcSig::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__SigSet
/// SigSet.msg
/// 信号集合定义

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::SigSet::default())
  }
}

impl rosidl_runtime_rs::Message for SigSet {
  type RmwMsg = super::msg::rmw::SigSet;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        robot_sig: msg.robot_sig,
        motion_sig: msg.motion_sig,
        sound_sig: msg.sound_sig,
        led_sig: msg.led_sig,
        facial_sig: msg.facial_sig,
        reserve: msg.reserve,
        funcdisable_sig: msg.funcdisable_sig,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      robot_sig: msg.robot_sig,
      motion_sig: msg.motion_sig,
      sound_sig: msg.sound_sig,
      led_sig: msg.led_sig,
      facial_sig: msg.facial_sig,
      reserve: msg.reserve,
      funcdisable_sig: msg.funcdisable_sig,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      robot_sig: msg.robot_sig,
      motion_sig: msg.motion_sig,
      sound_sig: msg.sound_sig,
      led_sig: msg.led_sig,
      facial_sig: msg.facial_sig,
      reserve: msg.reserve,
      funcdisable_sig: msg.funcdisable_sig,
    }
  }
}


// Corresponds to aimdk_msgs__msg__AgentProperties

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AgentProperties {

    // This member is not documented.
    #[allow(missing_docs)]
    pub properties: Vec<super::msg::AgentPropertiesValue>,

}



impl Default for AgentProperties {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::AgentProperties::default())
  }
}

impl rosidl_runtime_rs::Message for AgentProperties {
  type RmwMsg = super::msg::rmw::AgentProperties;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        properties: msg.properties
          .into_iter()
          .map(|elem| super::msg::AgentPropertiesValue::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        properties: msg.properties
          .iter()
          .map(|elem| super::msg::AgentPropertiesValue::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      properties: msg.properties
          .into_iter()
          .map(super::msg::AgentPropertiesValue::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__AgentPropertiesValue

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct AgentPropertiesValue {

    // This member is not documented.
    #[allow(missing_docs)]
    pub key: super::msg::AgentPropertyIdType,


    // This member is not documented.
    #[allow(missing_docs)]
    pub value: std::string::String,

}



impl Default for AgentPropertiesValue {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::AgentPropertiesValue::default())
  }
}

impl rosidl_runtime_rs::Message for AgentPropertiesValue {
  type RmwMsg = super::msg::rmw::AgentPropertiesValue;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        key: super::msg::AgentPropertyIdType::into_rmw_message(std::borrow::Cow::Owned(msg.key)).into_owned(),
        value: msg.value.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        key: super::msg::AgentPropertyIdType::into_rmw_message(std::borrow::Cow::Borrowed(&msg.key)).into_owned(),
        value: msg.value.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      key: super::msg::AgentPropertyIdType::from_rmw_message(msg.key),
      value: msg.value.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__AgentPropertyIdType

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::AgentPropertyIdType::default())
  }
}

impl rosidl_runtime_rs::Message for AgentPropertyIdType {
  type RmwMsg = super::msg::rmw::AgentPropertyIdType;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__AudioVadStateType

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::AudioVadStateType::default())
  }
}

impl rosidl_runtime_rs::Message for AudioVadStateType {
  type RmwMsg = super::msg::rmw::AudioVadStateType;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__PlayTtsRequest
/// 必要项

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayTtsRequest {

    // This member is not documented.
    #[allow(missing_docs)]
    pub text: std::string::String,

    /// 必要项，默认使用 INTERACTION_L6
    pub priority_level: super::msg::TtsPriorityLevel,

    /// 可选，非产品要求勿用，优先级加权参数(0-99)，最小单位为 1
    pub priority_weight: u32,

    /// 必要项，标识调用方来源
    pub domain: std::string::String,

    /// 可选，用于标识播报的请求id
    pub trace_id: std::string::String,

    /// 必要项，是否打断同等优先级播报（ true：打断；false：不打断，进入队列播报）
    pub is_interrupted: bool,

}



impl Default for PlayTtsRequest {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::PlayTtsRequest::default())
  }
}

impl rosidl_runtime_rs::Message for PlayTtsRequest {
  type RmwMsg = super::msg::rmw::PlayTtsRequest;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        text: msg.text.as_str().into(),
        priority_level: super::msg::TtsPriorityLevel::into_rmw_message(std::borrow::Cow::Owned(msg.priority_level)).into_owned(),
        priority_weight: msg.priority_weight,
        domain: msg.domain.as_str().into(),
        trace_id: msg.trace_id.as_str().into(),
        is_interrupted: msg.is_interrupted,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        text: msg.text.as_str().into(),
        priority_level: super::msg::TtsPriorityLevel::into_rmw_message(std::borrow::Cow::Borrowed(&msg.priority_level)).into_owned(),
      priority_weight: msg.priority_weight,
        domain: msg.domain.as_str().into(),
        trace_id: msg.trace_id.as_str().into(),
      is_interrupted: msg.is_interrupted,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      text: msg.text.to_string(),
      priority_level: super::msg::TtsPriorityLevel::from_rmw_message(msg.priority_level),
      priority_weight: msg.priority_weight,
      domain: msg.domain.to_string(),
      trace_id: msg.trace_id.to_string(),
      is_interrupted: msg.is_interrupted,
    }
  }
}


// Corresponds to aimdk_msgs__msg__PlayTtsResponse
/// PlayMediaFileRequest 同样复用此 rsp，file_name 放在 text 中

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayTtsResponse {

    // This member is not documented.
    #[allow(missing_docs)]
    pub text: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub priority_level: super::msg::TtsPriorityLevel,

    /// 加权参数(0-10)，最小单位为 1
    pub priority_weight: u32,

    /// 标识调用方来源
    pub domain: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub trace_id: std::string::String,

    /// 是否成功播放
    pub is_success: bool,

    /// 错误信息
    pub error_message: std::string::String,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::PlayTtsResponse::default())
  }
}

impl rosidl_runtime_rs::Message for PlayTtsResponse {
  type RmwMsg = super::msg::rmw::PlayTtsResponse;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        text: msg.text.as_str().into(),
        priority_level: super::msg::TtsPriorityLevel::into_rmw_message(std::borrow::Cow::Owned(msg.priority_level)).into_owned(),
        priority_weight: msg.priority_weight,
        domain: msg.domain.as_str().into(),
        trace_id: msg.trace_id.as_str().into(),
        is_success: msg.is_success,
        error_message: msg.error_message.as_str().into(),
        estimated_duration: msg.estimated_duration,
        error_code: msg.error_code,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        text: msg.text.as_str().into(),
        priority_level: super::msg::TtsPriorityLevel::into_rmw_message(std::borrow::Cow::Borrowed(&msg.priority_level)).into_owned(),
      priority_weight: msg.priority_weight,
        domain: msg.domain.as_str().into(),
        trace_id: msg.trace_id.as_str().into(),
      is_success: msg.is_success,
        error_message: msg.error_message.as_str().into(),
      estimated_duration: msg.estimated_duration,
      error_code: msg.error_code,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      text: msg.text.to_string(),
      priority_level: super::msg::TtsPriorityLevel::from_rmw_message(msg.priority_level),
      priority_weight: msg.priority_weight,
      domain: msg.domain.to_string(),
      trace_id: msg.trace_id.to_string(),
      is_success: msg.is_success,
      error_message: msg.error_message.to_string(),
      estimated_duration: msg.estimated_duration,
      error_code: msg.error_code,
    }
  }
}


// Corresponds to aimdk_msgs__msg__ProcessedAudioOutput

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ProcessedAudioOutput {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stream_id: u32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub audio_vad_state: super::msg::AudioVadStateType,


    // This member is not documented.
    #[allow(missing_docs)]
    pub audio_data: Vec<u8>,

}



impl Default for ProcessedAudioOutput {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ProcessedAudioOutput::default())
  }
}

impl rosidl_runtime_rs::Message for ProcessedAudioOutput {
  type RmwMsg = super::msg::rmw::ProcessedAudioOutput;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        stream_id: msg.stream_id,
        audio_vad_state: super::msg::AudioVadStateType::into_rmw_message(std::borrow::Cow::Owned(msg.audio_vad_state)).into_owned(),
        audio_data: msg.audio_data.as_slice().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      stream_id: msg.stream_id,
        audio_vad_state: super::msg::AudioVadStateType::into_rmw_message(std::borrow::Cow::Borrowed(&msg.audio_vad_state)).into_owned(),
        audio_data: msg.audio_data.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      stream_id: msg.stream_id,
      audio_vad_state: super::msg::AudioVadStateType::from_rmw_message(msg.audio_vad_state),
      audio_data: msg.audio_data.into(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__TtsPriorityLevel

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::TtsPriorityLevel::default())
  }
}

impl rosidl_runtime_rs::Message for TtsPriorityLevel {
  type RmwMsg = super::msg::rmw::TtsPriorityLevel;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__McAction
/// 定义枚举字段

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McAction::default())
  }
}

impl rosidl_runtime_rs::Message for McAction {
  type RmwMsg = super::msg::rmw::McAction;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__McActionCommand
/// Action

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McActionCommand {

    // This member is not documented.
    #[allow(missing_docs)]
    pub action: super::msg::McAction,

    /// 描述
    pub action_desc: std::string::String,

}



impl Default for McActionCommand {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McActionCommand::default())
  }
}

impl rosidl_runtime_rs::Message for McActionCommand {
  type RmwMsg = super::msg::rmw::McActionCommand;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        action: super::msg::McAction::into_rmw_message(std::borrow::Cow::Owned(msg.action)).into_owned(),
        action_desc: msg.action_desc.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        action: super::msg::McAction::into_rmw_message(std::borrow::Cow::Borrowed(&msg.action)).into_owned(),
        action_desc: msg.action_desc.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      action: super::msg::McAction::from_rmw_message(msg.action),
      action_desc: msg.action_desc.to_string(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__McActionInfo
/// 当前运行的Action

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McActionInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub current_action: super::msg::McAction,

    /// 描述
    pub action_desc: std::string::String,

    /// Action状态
    pub status: super::msg::McActionStatus,

}



impl Default for McActionInfo {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McActionInfo::default())
  }
}

impl rosidl_runtime_rs::Message for McActionInfo {
  type RmwMsg = super::msg::rmw::McActionInfo;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        current_action: super::msg::McAction::into_rmw_message(std::borrow::Cow::Owned(msg.current_action)).into_owned(),
        action_desc: msg.action_desc.as_str().into(),
        status: super::msg::McActionStatus::into_rmw_message(std::borrow::Cow::Owned(msg.status)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        current_action: super::msg::McAction::into_rmw_message(std::borrow::Cow::Borrowed(&msg.current_action)).into_owned(),
        action_desc: msg.action_desc.as_str().into(),
        status: super::msg::McActionStatus::into_rmw_message(std::borrow::Cow::Borrowed(&msg.status)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      current_action: super::msg::McAction::from_rmw_message(msg.current_action),
      action_desc: msg.action_desc.to_string(),
      status: super::msg::McActionStatus::from_rmw_message(msg.status),
    }
  }
}


// Corresponds to aimdk_msgs__msg__McActionStatus
/// 定义枚举字段

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McActionStatus::default())
  }
}

impl rosidl_runtime_rs::Message for McActionStatus {
  type RmwMsg = super::msg::rmw::McActionStatus;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__McCommonState
/// -----------------------------------------------------------------------------------
/// 机器人运控状态
/// -----------------------------------------------------------------------------------

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McCommonState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,

    /// ------------ 输入源信息 ------------ #
    pub input_source: super::msg::McInputSource,

    /// ----------- Action 信息 ----------- #
    pub action_info: super::msg::McActionInfo,

    /// --------- 机器运行模型信息 ---------- #
    pub runtime_model: super::msg::McRuntimeModel,

    /// --------- 动作运行信息 ---------- #
    pub motion_status: super::msg::McMotionStatus,

    /// --------- 伺服控制运行信息 ---------- #
    pub servo_status: super::msg::McServoStatus,

    /// --------- 有限状态机状态 ---------- #
    pub fsm_state: super::msg::McFsmState,

    /// --------- 机器人姿态状态 ---------- #
    pub body_status: super::msg::McBodyPoseStatus,

    /// --------- 走跑速度状态 ---------- #
    pub speed_status: super::msg::McLocomotionSpeedStatus,

}



impl Default for McCommonState {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McCommonState::default())
  }
}

impl rosidl_runtime_rs::Message for McCommonState {
  type RmwMsg = super::msg::rmw::McCommonState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        input_source: super::msg::McInputSource::into_rmw_message(std::borrow::Cow::Owned(msg.input_source)).into_owned(),
        action_info: super::msg::McActionInfo::into_rmw_message(std::borrow::Cow::Owned(msg.action_info)).into_owned(),
        runtime_model: super::msg::McRuntimeModel::into_rmw_message(std::borrow::Cow::Owned(msg.runtime_model)).into_owned(),
        motion_status: super::msg::McMotionStatus::into_rmw_message(std::borrow::Cow::Owned(msg.motion_status)).into_owned(),
        servo_status: super::msg::McServoStatus::into_rmw_message(std::borrow::Cow::Owned(msg.servo_status)).into_owned(),
        fsm_state: super::msg::McFsmState::into_rmw_message(std::borrow::Cow::Owned(msg.fsm_state)).into_owned(),
        body_status: super::msg::McBodyPoseStatus::into_rmw_message(std::borrow::Cow::Owned(msg.body_status)).into_owned(),
        speed_status: super::msg::McLocomotionSpeedStatus::into_rmw_message(std::borrow::Cow::Owned(msg.speed_status)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        input_source: super::msg::McInputSource::into_rmw_message(std::borrow::Cow::Borrowed(&msg.input_source)).into_owned(),
        action_info: super::msg::McActionInfo::into_rmw_message(std::borrow::Cow::Borrowed(&msg.action_info)).into_owned(),
        runtime_model: super::msg::McRuntimeModel::into_rmw_message(std::borrow::Cow::Borrowed(&msg.runtime_model)).into_owned(),
        motion_status: super::msg::McMotionStatus::into_rmw_message(std::borrow::Cow::Borrowed(&msg.motion_status)).into_owned(),
        servo_status: super::msg::McServoStatus::into_rmw_message(std::borrow::Cow::Borrowed(&msg.servo_status)).into_owned(),
        fsm_state: super::msg::McFsmState::into_rmw_message(std::borrow::Cow::Borrowed(&msg.fsm_state)).into_owned(),
        body_status: super::msg::McBodyPoseStatus::into_rmw_message(std::borrow::Cow::Borrowed(&msg.body_status)).into_owned(),
        speed_status: super::msg::McLocomotionSpeedStatus::into_rmw_message(std::borrow::Cow::Borrowed(&msg.speed_status)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      input_source: super::msg::McInputSource::from_rmw_message(msg.input_source),
      action_info: super::msg::McActionInfo::from_rmw_message(msg.action_info),
      runtime_model: super::msg::McRuntimeModel::from_rmw_message(msg.runtime_model),
      motion_status: super::msg::McMotionStatus::from_rmw_message(msg.motion_status),
      servo_status: super::msg::McServoStatus::from_rmw_message(msg.servo_status),
      fsm_state: super::msg::McFsmState::from_rmw_message(msg.fsm_state),
      body_status: super::msg::McBodyPoseStatus::from_rmw_message(msg.body_status),
      speed_status: super::msg::McLocomotionSpeedStatus::from_rmw_message(msg.speed_status),
    }
  }
}


// Corresponds to aimdk_msgs__msg__McBodyPoseStatus

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McBodyPoseStatus::default())
  }
}

impl rosidl_runtime_rs::Message for McBodyPoseStatus {
  type RmwMsg = super::msg::rmw::McBodyPoseStatus;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__McFsmState
/// -----------------------------------------------------------------------------------
/// 机器人运控状态 - 有限状态机状态
/// -----------------------------------------------------------------------------------

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McFsmState::default())
  }
}

impl rosidl_runtime_rs::Message for McFsmState {
  type RmwMsg = super::msg::rmw::McFsmState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        current_state: msg.current_state,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      current_state: msg.current_state,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      current_state: msg.current_state,
    }
  }
}


// Corresponds to aimdk_msgs__msg__McMotionStatus
/// -----------------------------------------------------------------------------------
/// 机器人运控状态 - 动作运行信息
/// -----------------------------------------------------------------------------------

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McMotionStatus {
    /// 动作运行状态
    pub player_state: super::msg::McPlayerState,

    /// 控制区域
    pub control_area: super::msg::McControlArea,

    /// 动作名称
    pub motion: std::string::String,

    /// 动作类型
    pub type_: super::msg::McMotionType,

}



impl Default for McMotionStatus {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McMotionStatus::default())
  }
}

impl rosidl_runtime_rs::Message for McMotionStatus {
  type RmwMsg = super::msg::rmw::McMotionStatus;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        player_state: super::msg::McPlayerState::into_rmw_message(std::borrow::Cow::Owned(msg.player_state)).into_owned(),
        control_area: super::msg::McControlArea::into_rmw_message(std::borrow::Cow::Owned(msg.control_area)).into_owned(),
        motion: msg.motion.as_str().into(),
        type_: super::msg::McMotionType::into_rmw_message(std::borrow::Cow::Owned(msg.type_)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        player_state: super::msg::McPlayerState::into_rmw_message(std::borrow::Cow::Borrowed(&msg.player_state)).into_owned(),
        control_area: super::msg::McControlArea::into_rmw_message(std::borrow::Cow::Borrowed(&msg.control_area)).into_owned(),
        motion: msg.motion.as_str().into(),
        type_: super::msg::McMotionType::into_rmw_message(std::borrow::Cow::Borrowed(&msg.type_)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      player_state: super::msg::McPlayerState::from_rmw_message(msg.player_state),
      control_area: super::msg::McControlArea::from_rmw_message(msg.control_area),
      motion: msg.motion.to_string(),
      type_: super::msg::McMotionType::from_rmw_message(msg.type_),
    }
  }
}


// Corresponds to aimdk_msgs__msg__McServoStatus
/// -----------------------------------------------------------------------------------
/// 机器人运控状态 - 伺服控制运行状态
/// -----------------------------------------------------------------------------------

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McServoStatus::default())
  }
}

impl rosidl_runtime_rs::Message for McServoStatus {
  type RmwMsg = super::msg::rmw::McServoStatus;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        squat_enable: msg.squat_enable,
        squat_offset: msg.squat_offset,
        squat_limit: msg.squat_limit,
        head_yaw_offset: msg.head_yaw_offset,
        head_pitch_offset: msg.head_pitch_offset,
        waist_yaw_offset: msg.waist_yaw_offset,
        waist_pitch_offset: msg.waist_pitch_offset,
        waist_roll_offset: msg.waist_roll_offset,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      squat_enable: msg.squat_enable,
      squat_offset: msg.squat_offset,
      squat_limit: msg.squat_limit,
      head_yaw_offset: msg.head_yaw_offset,
      head_pitch_offset: msg.head_pitch_offset,
      waist_yaw_offset: msg.waist_yaw_offset,
      waist_pitch_offset: msg.waist_pitch_offset,
      waist_roll_offset: msg.waist_roll_offset,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      squat_enable: msg.squat_enable,
      squat_offset: msg.squat_offset,
      squat_limit: msg.squat_limit,
      head_yaw_offset: msg.head_yaw_offset,
      head_pitch_offset: msg.head_pitch_offset,
      waist_yaw_offset: msg.waist_yaw_offset,
      waist_pitch_offset: msg.waist_pitch_offset,
      waist_roll_offset: msg.waist_roll_offset,
    }
  }
}


// Corresponds to aimdk_msgs__msg__McLocomotionSpeedBounds

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McLocomotionSpeedBounds {
    /// maximum reverse speed (-)
    pub min_value: f64,

    /// maximum forward speed (+)
    pub max_value: f64,

}



impl Default for McLocomotionSpeedBounds {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McLocomotionSpeedBounds::default())
  }
}

impl rosidl_runtime_rs::Message for McLocomotionSpeedBounds {
  type RmwMsg = super::msg::rmw::McLocomotionSpeedBounds;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        min_value: msg.min_value,
        max_value: msg.max_value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      min_value: msg.min_value,
      max_value: msg.max_value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      min_value: msg.min_value,
      max_value: msg.max_value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__McLocomotionSpeedMode

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McLocomotionSpeedMode::default())
  }
}

impl rosidl_runtime_rs::Message for McLocomotionSpeedMode {
  type RmwMsg = super::msg::rmw::McLocomotionSpeedMode;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__McLocomotionSpeedStatus

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McLocomotionSpeedStatus {
    /// speed mode
    pub speed_mode: super::msg::McLocomotionSpeedMode,

    /// forward  (+ | front, - | back)
    pub forward_bounds: super::msg::McLocomotionSpeedBounds,

    /// lateral  (+ | left, - | right)
    pub lateral_bounds: super::msg::McLocomotionSpeedBounds,

    /// rotation (+ | left rotation, - | right rotation)
    pub angular_bounds: super::msg::McLocomotionSpeedBounds,

}



impl Default for McLocomotionSpeedStatus {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McLocomotionSpeedStatus::default())
  }
}

impl rosidl_runtime_rs::Message for McLocomotionSpeedStatus {
  type RmwMsg = super::msg::rmw::McLocomotionSpeedStatus;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        speed_mode: super::msg::McLocomotionSpeedMode::into_rmw_message(std::borrow::Cow::Owned(msg.speed_mode)).into_owned(),
        forward_bounds: super::msg::McLocomotionSpeedBounds::into_rmw_message(std::borrow::Cow::Owned(msg.forward_bounds)).into_owned(),
        lateral_bounds: super::msg::McLocomotionSpeedBounds::into_rmw_message(std::borrow::Cow::Owned(msg.lateral_bounds)).into_owned(),
        angular_bounds: super::msg::McLocomotionSpeedBounds::into_rmw_message(std::borrow::Cow::Owned(msg.angular_bounds)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        speed_mode: super::msg::McLocomotionSpeedMode::into_rmw_message(std::borrow::Cow::Borrowed(&msg.speed_mode)).into_owned(),
        forward_bounds: super::msg::McLocomotionSpeedBounds::into_rmw_message(std::borrow::Cow::Borrowed(&msg.forward_bounds)).into_owned(),
        lateral_bounds: super::msg::McLocomotionSpeedBounds::into_rmw_message(std::borrow::Cow::Borrowed(&msg.lateral_bounds)).into_owned(),
        angular_bounds: super::msg::McLocomotionSpeedBounds::into_rmw_message(std::borrow::Cow::Borrowed(&msg.angular_bounds)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      speed_mode: super::msg::McLocomotionSpeedMode::from_rmw_message(msg.speed_mode),
      forward_bounds: super::msg::McLocomotionSpeedBounds::from_rmw_message(msg.forward_bounds),
      lateral_bounds: super::msg::McLocomotionSpeedBounds::from_rmw_message(msg.lateral_bounds),
      angular_bounds: super::msg::McLocomotionSpeedBounds::from_rmw_message(msg.angular_bounds),
    }
  }
}


// Corresponds to aimdk_msgs__msg__McControlArea

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McControlArea::default())
  }
}

impl rosidl_runtime_rs::Message for McControlArea {
  type RmwMsg = super::msg::rmw::McControlArea;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__McHandStatus
/// 手部状态

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McHandStatus::default())
  }
}

impl rosidl_runtime_rs::Message for McHandStatus {
  type RmwMsg = super::msg::rmw::McHandStatus;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__McInputAction
/// 输入源操作

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McInputAction::default())
  }
}

impl rosidl_runtime_rs::Message for McInputAction {
  type RmwMsg = super::msg::rmw::McInputAction;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__McInputSource
/// -----------------------------------------------------------------------------------
/// 机器人运控状态 - 输入源信息
/// -----------------------------------------------------------------------------------

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McInputSource {
    /// 输入源名称（rc/vr/app_proxy/interaction/pnc）
    pub name: std::string::String,

    /// 输入源优先级(0-100)
    pub priority: i32,

    /// 超时时间(ms), 默认 1000 ms
    pub timeout: i32,

}



impl Default for McInputSource {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McInputSource::default())
  }
}

impl rosidl_runtime_rs::Message for McInputSource {
  type RmwMsg = super::msg::rmw::McInputSource;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
        priority: msg.priority,
        timeout: msg.timeout,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
      priority: msg.priority,
      timeout: msg.timeout,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      name: msg.name.to_string(),
      priority: msg.priority,
      timeout: msg.timeout,
    }
  }
}


// Corresponds to aimdk_msgs__msg__McLocomotionVelocity
/// 消息头

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McLocomotionVelocity {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,

    /// 输入源
    pub source: std::string::String,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McLocomotionVelocity::default())
  }
}

impl rosidl_runtime_rs::Message for McLocomotionVelocity {
  type RmwMsg = super::msg::rmw::McLocomotionVelocity;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        source: msg.source.as_str().into(),
        forward_velocity: msg.forward_velocity,
        lateral_velocity: msg.lateral_velocity,
        angular_velocity: msg.angular_velocity,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        source: msg.source.as_str().into(),
      forward_velocity: msg.forward_velocity,
      lateral_velocity: msg.lateral_velocity,
      angular_velocity: msg.angular_velocity,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      source: msg.source.to_string(),
      forward_velocity: msg.forward_velocity,
      lateral_velocity: msg.lateral_velocity,
      angular_velocity: msg.angular_velocity,
    }
  }
}


// Corresponds to aimdk_msgs__msg__McMotionType

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McMotionType::default())
  }
}

impl rosidl_runtime_rs::Message for McMotionType {
  type RmwMsg = super::msg::rmw::McMotionType;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__McPlayerState
/// -----------------------------------------------------------------------------------
/// 机器人运控状态 - 上肢动作运行状态
/// -----------------------------------------------------------------------------------

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McPlayerState::default())
  }
}

impl rosidl_runtime_rs::Message for McPlayerState {
  type RmwMsg = super::msg::rmw::McPlayerState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__McPresetMotion
/// 预设动作

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McPresetMotion::default())
  }
}

impl rosidl_runtime_rs::Message for McPresetMotion {
  type RmwMsg = super::msg::rmw::McPresetMotion;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__McRuntimeModel
/// -----------------------------------------------------------------------------------
/// 机器人运控状态 - 运行模型信息
/// -----------------------------------------------------------------------------------

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct McRuntimeModel {
    /// 腰部状态
    pub waist_status: bool,

    /// 左手手部状态
    pub left_hand_status: super::msg::McHandStatus,

    /// 右手手部状态
    pub right_hand_status: super::msg::McHandStatus,

}



impl Default for McRuntimeModel {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::McRuntimeModel::default())
  }
}

impl rosidl_runtime_rs::Message for McRuntimeModel {
  type RmwMsg = super::msg::rmw::McRuntimeModel;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        waist_status: msg.waist_status,
        left_hand_status: super::msg::McHandStatus::into_rmw_message(std::borrow::Cow::Owned(msg.left_hand_status)).into_owned(),
        right_hand_status: super::msg::McHandStatus::into_rmw_message(std::borrow::Cow::Owned(msg.right_hand_status)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      waist_status: msg.waist_status,
        left_hand_status: super::msg::McHandStatus::into_rmw_message(std::borrow::Cow::Borrowed(&msg.left_hand_status)).into_owned(),
        right_hand_status: super::msg::McHandStatus::into_rmw_message(std::borrow::Cow::Borrowed(&msg.right_hand_status)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      waist_status: msg.waist_status,
      left_hand_status: super::msg::McHandStatus::from_rmw_message(msg.left_hand_status),
      right_hand_status: super::msg::McHandStatus::from_rmw_message(msg.right_hand_status),
    }
  }
}


// Corresponds to aimdk_msgs__msg__UpperBodyCommandArray
/// 上半身（头 + 双臂 + 手）关节/目标指令，供运动控制或下游分解为 HAL 关节命令。
/// 与 McBodyPose（躯干/站姿）正交：本消息侧重头、手臂与末端手的目标。

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct UpperBodyCommandArray {
    /// 消息头（时间戳、坐标系、序列号等）
    pub header: super::msg::MessageHeader,

    /// 指令来源标识，便于仲裁与调试（例如 teleop、planner、replay 等）
    pub source: std::string::String,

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
    pub hand_pos: Vec<f64>,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::UpperBodyCommandArray::default())
  }
}

impl rosidl_runtime_rs::Message for UpperBodyCommandArray {
  type RmwMsg = super::msg::rmw::UpperBodyCommandArray;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        source: msg.source.as_str().into(),
        hand_sub_mode: msg.hand_sub_mode,
        head_pos: msg.head_pos,
        arm_pos: msg.arm_pos,
        hand_pos: msg.hand_pos.as_slice().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        source: msg.source.as_str().into(),
      hand_sub_mode: msg.hand_sub_mode,
        head_pos: msg.head_pos,
        arm_pos: msg.arm_pos,
        hand_pos: msg.hand_pos.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      source: msg.source.to_string(),
      hand_sub_mode: msg.hand_sub_mode,
      head_pos: msg.head_pos,
      arm_pos: msg.arm_pos,
      hand_pos: msg.hand_pos.into(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__HRPoint
/// --------------------------------------------------------------------------------------------------------------
/// 高精度点的数据结构
/// --------------------------------------------------------------------------------------------------------------

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct HRPoint {
    /// -------------------------------------------------------------
    /// 点位id
    pub point_id: i32,

    /// -------------------------------------------------------------
    /// 高精度点的实时位姿
    pub pose: geometry_msgs::msg::Pose,

    /// -------------------------------------------------------------
    /// 高精度点关联的二维码点坐标
    pub qr_list: Vec<super::msg::QRCode>,

    /// -------------------------------------------------------------
    /// 是否是头部相机
    pub use_head: bool,

}



impl Default for HRPoint {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::HRPoint::default())
  }
}

impl rosidl_runtime_rs::Message for HRPoint {
  type RmwMsg = super::msg::rmw::HRPoint;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        point_id: msg.point_id,
        pose: geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Owned(msg.pose)).into_owned(),
        qr_list: msg.qr_list
          .into_iter()
          .map(|elem| super::msg::QRCode::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        use_head: msg.use_head,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      point_id: msg.point_id,
        pose: geometry_msgs::msg::Pose::into_rmw_message(std::borrow::Cow::Borrowed(&msg.pose)).into_owned(),
        qr_list: msg.qr_list
          .iter()
          .map(|elem| super::msg::QRCode::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      use_head: msg.use_head,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      point_id: msg.point_id,
      pose: geometry_msgs::msg::Pose::from_rmw_message(msg.pose),
      qr_list: msg.qr_list
          .into_iter()
          .map(super::msg::QRCode::from_rmw_message)
          .collect(),
      use_head: msg.use_head,
    }
  }
}


// Corresponds to aimdk_msgs__msg__NaviPoint
/// --------------------------------------------------------------------------------------------------------------
/// 导航点的数据结构
/// --------------------------------------------------------------------------------------------------------------

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct NaviPoint {
    /// -------------------------------------------------------------
    /// 点位id
    pub point_id: i32,

    /// -------------------------------------------------------------
    /// 导航点，二维坐标位姿
    pub navi_point: geometry_msgs::msg::Pose2D,

}



impl Default for NaviPoint {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::NaviPoint::default())
  }
}

impl rosidl_runtime_rs::Message for NaviPoint {
  type RmwMsg = super::msg::rmw::NaviPoint;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        point_id: msg.point_id,
        navi_point: geometry_msgs::msg::Pose2D::into_rmw_message(std::borrow::Cow::Owned(msg.navi_point)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      point_id: msg.point_id,
        navi_point: geometry_msgs::msg::Pose2D::into_rmw_message(std::borrow::Cow::Borrowed(&msg.navi_point)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      point_id: msg.point_id,
      navi_point: geometry_msgs::msg::Pose2D::from_rmw_message(msg.navi_point),
    }
  }
}


// Corresponds to aimdk_msgs__msg__Path
/// --------------------------------------------------------------------------------------------------------------
/// 路径的数据结构
/// --------------------------------------------------------------------------------------------------------------

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Path {
    /// -------------------------------------------------------------
    /// 路径id
    pub path_id: i32,

    /// -------------------------------------------------------------
    /// 导航点，二维坐标位姿
    pub points: Vec<geometry_msgs::msg::Pose2D>,

}



impl Default for Path {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::Path::default())
  }
}

impl rosidl_runtime_rs::Message for Path {
  type RmwMsg = super::msg::rmw::Path;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        path_id: msg.path_id,
        points: msg.points
          .into_iter()
          .map(|elem| geometry_msgs::msg::Pose2D::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      path_id: msg.path_id,
        points: msg.points
          .iter()
          .map(|elem| geometry_msgs::msg::Pose2D::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      path_id: msg.path_id,
      points: msg.points
          .into_iter()
          .map(geometry_msgs::msg::Pose2D::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to aimdk_msgs__msg__QRPoint
/// --------------------------------------------------------------------------------------------------------------
/// 二维码点的数据结构
/// --------------------------------------------------------------------------------------------------------------

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct QRPoint {
    /// -------------------------------------------------------------
    /// 点位id
    pub point_id: i32,

    /// -------------------------------------------------------------
    /// 二维码
    pub qr_code: super::msg::QRCode,

}



impl Default for QRPoint {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::QRPoint::default())
  }
}

impl rosidl_runtime_rs::Message for QRPoint {
  type RmwMsg = super::msg::rmw::QRPoint;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        point_id: msg.point_id,
        qr_code: super::msg::QRCode::into_rmw_message(std::borrow::Cow::Owned(msg.qr_code)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      point_id: msg.point_id,
        qr_code: super::msg::QRCode::into_rmw_message(std::borrow::Cow::Borrowed(&msg.qr_code)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      point_id: msg.point_id,
      qr_code: super::msg::QRCode::from_rmw_message(msg.qr_code),
    }
  }
}


// Corresponds to aimdk_msgs__msg__Region
/// --------------------------------------------------------------------------------------------------------------
/// 拓扑结构的区域状态
/// --------------------------------------------------------------------------------------------------------------

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    pub name: std::string::String,

    /// -------------------------------------------------------------
    /// 闭合多边形区域的有序顶点，首尾数据不重合
    pub polygon: geometry_msgs::msg::Polygon,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::Region::default())
  }
}

impl rosidl_runtime_rs::Message for Region {
  type RmwMsg = super::msg::rmw::Region;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        type_: msg.type_,
        drawing_type: msg.drawing_type,
        name: msg.name.as_str().into(),
        polygon: geometry_msgs::msg::Polygon::into_rmw_message(std::borrow::Cow::Owned(msg.polygon)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      type_: msg.type_,
      drawing_type: msg.drawing_type,
        name: msg.name.as_str().into(),
        polygon: geometry_msgs::msg::Polygon::into_rmw_message(std::borrow::Cow::Borrowed(&msg.polygon)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      type_: msg.type_,
      drawing_type: msg.drawing_type,
      name: msg.name.to_string(),
      polygon: geometry_msgs::msg::Polygon::from_rmw_message(msg.polygon),
    }
  }
}


// Corresponds to aimdk_msgs__msg__SmSystemState

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SmSystemState {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,

    /// 系统状态
    pub cur_state: std::string::String,

    /// 系统当前情况
    pub cur_status: super::msg::SystemStatus,

}



impl Default for SmSystemState {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::SmSystemState::default())
  }
}

impl rosidl_runtime_rs::Message for SmSystemState {
  type RmwMsg = super::msg::rmw::SmSystemState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        cur_state: msg.cur_state.as_str().into(),
        cur_status: super::msg::SystemStatus::into_rmw_message(std::borrow::Cow::Owned(msg.cur_status)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        cur_state: msg.cur_state.as_str().into(),
        cur_status: super::msg::SystemStatus::into_rmw_message(std::borrow::Cow::Borrowed(&msg.cur_status)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      cur_state: msg.cur_state.to_string(),
      cur_status: super::msg::SystemStatus::from_rmw_message(msg.cur_status),
    }
  }
}


// Corresponds to aimdk_msgs__msg__SystemStatus

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::SystemStatus::default())
  }
}

impl rosidl_runtime_rs::Message for SystemStatus {
  type RmwMsg = super::msg::rmw::SystemStatus;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      value: msg.value,
    }
  }
}


// Corresponds to aimdk_msgs__msg__FixLineIntroState
/// 定义固定路线讲解任务状态

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct FixLineIntroState {
    /// 用户预设置任务的 id, 若未设置过 set_task_id = 0
    /// 用户预设置任务的别名, 若未设置过 set_task_name = ""
    pub set_task_id: u64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub set_task_name: std::string::String,

    /// 任务别名：用户取的任务别名
    /// 任务ID：全局唯一的id, 创建任务时生成(目前只有创建的导览任务):
    pub task_name: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub task_id: u64,

    /// 地图别名：用户取的任务别名. 若当前任务依赖地图时字段有效
    /// 地图ID：全局唯一的id, 创建地图时生成:
    pub map_name: std::string::String,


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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::FixLineIntroState::default())
  }
}

impl rosidl_runtime_rs::Message for FixLineIntroState {
  type RmwMsg = super::msg::rmw::FixLineIntroState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        set_task_id: msg.set_task_id,
        set_task_name: msg.set_task_name.as_str().into(),
        task_name: msg.task_name.as_str().into(),
        task_id: msg.task_id,
        map_name: msg.map_name.as_str().into(),
        map_id: msg.map_id,
        rest_site_number: msg.rest_site_number,
        fix_line_intro_state: msg.fix_line_intro_state,
        cur_target_id: msg.cur_target_id,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      set_task_id: msg.set_task_id,
        set_task_name: msg.set_task_name.as_str().into(),
        task_name: msg.task_name.as_str().into(),
      task_id: msg.task_id,
        map_name: msg.map_name.as_str().into(),
      map_id: msg.map_id,
      rest_site_number: msg.rest_site_number,
      fix_line_intro_state: msg.fix_line_intro_state,
      cur_target_id: msg.cur_target_id,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      set_task_id: msg.set_task_id,
      set_task_name: msg.set_task_name.to_string(),
      task_name: msg.task_name.to_string(),
      task_id: msg.task_id,
      map_name: msg.map_name.to_string(),
      map_id: msg.map_id,
      rest_site_number: msg.rest_site_number,
      fix_line_intro_state: msg.fix_line_intro_state,
      cur_target_id: msg.cur_target_id,
    }
  }
}


// Corresponds to aimdk_msgs__msg__PilotState
/// 定义领航任务状态

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PilotState {
    /// 目标点别名：若导航至POI，即POI别名； 若导航至讲解点，即讲解点别名
    /// 目标点ID：若导航至POI，即POI ID(创建POI时生成)； 若导航至讲解点，即讲解ID
    pub target_name: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub target_id: u64,

    /// 仅在导航至讲解任务创建的讲解点时有效
    /// 讲解任务别名：用户取的任务别名
    /// 讲解任务ID
    pub intro_task_name: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub intro_task_id: u64,

    /// 地图别名：用户取的任务别名. 若当前任务依赖地图时字段有效
    /// 地图ID：全局唯一的id, 创建地图时生成:
    pub map_name: std::string::String,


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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::PilotState::default())
  }
}

impl rosidl_runtime_rs::Message for PilotState {
  type RmwMsg = super::msg::rmw::PilotState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        target_name: msg.target_name.as_str().into(),
        target_id: msg.target_id,
        intro_task_name: msg.intro_task_name.as_str().into(),
        intro_task_id: msg.intro_task_id,
        map_name: msg.map_name.as_str().into(),
        map_id: msg.map_id,
        pilot_state: msg.pilot_state,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        target_name: msg.target_name.as_str().into(),
      target_id: msg.target_id,
        intro_task_name: msg.intro_task_name.as_str().into(),
      intro_task_id: msg.intro_task_id,
        map_name: msg.map_name.as_str().into(),
      map_id: msg.map_id,
      pilot_state: msg.pilot_state,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      target_name: msg.target_name.to_string(),
      target_id: msg.target_id,
      intro_task_name: msg.intro_task_name.to_string(),
      intro_task_id: msg.intro_task_id,
      map_name: msg.map_name.to_string(),
      map_id: msg.map_id,
      pilot_state: msg.pilot_state,
    }
  }
}


// Corresponds to aimdk_msgs__msg__PncTaskRequest
/// PncTaskRequest.msg

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PncTaskRequest {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,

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
    pub target_pose: geometry_msgs::msg::PoseStamped,

    /// 指引线仅考虑<x,y>, target_pose设置为目标姿态(yaw)
    pub reference_line: Vec<geometry_msgs::msg::Pose2D>,

    /// 目标范围半径, 当 target_pose 被占据时，用于判断该次导航的目标点是否可以到达
    pub target_pose_radius: f64,

    /// 最大运行速度
    pub max_forward_speed: f32,

    /// 群控模式，轨迹的路点位置
    pub trajectory_pos: Vec<geometry_msgs::msg::Pose2D>,

    /// 群控模式，轨迹的路点速度vx vy wz的填入
    pub trajectory_vel: Vec<geometry_msgs::msg::Twist>,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::PncTaskRequest::default())
  }
}

impl rosidl_runtime_rs::Message for PncTaskRequest {
  type RmwMsg = super::msg::rmw::PncTaskRequest;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        task_type: msg.task_type,
        task_request: msg.task_request,
        pnc_mode: msg.pnc_mode,
        task_id: msg.task_id,
        map_id: msg.map_id,
        target_pose: geometry_msgs::msg::PoseStamped::into_rmw_message(std::borrow::Cow::Owned(msg.target_pose)).into_owned(),
        reference_line: msg.reference_line
          .into_iter()
          .map(|elem| geometry_msgs::msg::Pose2D::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        target_pose_radius: msg.target_pose_radius,
        max_forward_speed: msg.max_forward_speed,
        trajectory_pos: msg.trajectory_pos
          .into_iter()
          .map(|elem| geometry_msgs::msg::Pose2D::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        trajectory_vel: msg.trajectory_vel
          .into_iter()
          .map(|elem| geometry_msgs::msg::Twist::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
        play_timestamp: msg.play_timestamp,
        time_duration: msg.time_duration,
        reserve_info: msg.reserve_info,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      task_type: msg.task_type,
      task_request: msg.task_request,
      pnc_mode: msg.pnc_mode,
      task_id: msg.task_id,
      map_id: msg.map_id,
        target_pose: geometry_msgs::msg::PoseStamped::into_rmw_message(std::borrow::Cow::Borrowed(&msg.target_pose)).into_owned(),
        reference_line: msg.reference_line
          .iter()
          .map(|elem| geometry_msgs::msg::Pose2D::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      target_pose_radius: msg.target_pose_radius,
      max_forward_speed: msg.max_forward_speed,
        trajectory_pos: msg.trajectory_pos
          .iter()
          .map(|elem| geometry_msgs::msg::Pose2D::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
        trajectory_vel: msg.trajectory_vel
          .iter()
          .map(|elem| geometry_msgs::msg::Twist::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      play_timestamp: msg.play_timestamp,
      time_duration: msg.time_duration,
        reserve_info: msg.reserve_info,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      task_type: msg.task_type,
      task_request: msg.task_request,
      pnc_mode: msg.pnc_mode,
      task_id: msg.task_id,
      map_id: msg.map_id,
      target_pose: geometry_msgs::msg::PoseStamped::from_rmw_message(msg.target_pose),
      reference_line: msg.reference_line
          .into_iter()
          .map(geometry_msgs::msg::Pose2D::from_rmw_message)
          .collect(),
      target_pose_radius: msg.target_pose_radius,
      max_forward_speed: msg.max_forward_speed,
      trajectory_pos: msg.trajectory_pos
          .into_iter()
          .map(geometry_msgs::msg::Pose2D::from_rmw_message)
          .collect(),
      trajectory_vel: msg.trajectory_vel
          .into_iter()
          .map(geometry_msgs::msg::Twist::from_rmw_message)
          .collect(),
      play_timestamp: msg.play_timestamp,
      time_duration: msg.time_duration,
      reserve_info: msg.reserve_info,
    }
  }
}


// Corresponds to aimdk_msgs__msg__PncTaskResponse
/// PncTaskResponse.msg

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PncTaskResponse {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: super::msg::MessageHeader,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::PncTaskResponse::default())
  }
}

impl rosidl_runtime_rs::Message for PncTaskResponse {
  type RmwMsg = super::msg::rmw::PncTaskResponse;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        task_type: msg.task_type,
        task_id: msg.task_id,
        map_id: msg.map_id,
        task_status: msg.task_status,
        reserve_info: msg.reserve_info,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: super::msg::MessageHeader::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      task_type: msg.task_type,
      task_id: msg.task_id,
      map_id: msg.map_id,
      task_status: msg.task_status,
        reserve_info: msg.reserve_info,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: super::msg::MessageHeader::from_rmw_message(msg.header),
      task_type: msg.task_type,
      task_id: msg.task_id,
      map_id: msg.map_id,
      task_status: msg.task_status,
      reserve_info: msg.reserve_info,
    }
  }
}


// Corresponds to aimdk_msgs__msg__TaskMasterState
/// 定义(顶层)主状态

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    pub loc_map_name: std::string::String,

    /// 任意状态，用户预设置任务相关字段，总是有效：
    /// [main_state]=[TM_MAIN_STATE_FIX_LINE_INTRO]时，其他相关字段有效
    pub fix_line_intro_state: super::msg::FixLineIntroState,

    /// [main_state]=[TM_MAIN_STATE_PILOT]时字段有效：
    pub pilot_state: super::msg::PilotState,

    /// 保留信息
    pub reserve_info: std::string::String,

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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::TaskMasterState::default())
  }
}

impl rosidl_runtime_rs::Message for TaskMasterState {
  type RmwMsg = super::msg::rmw::TaskMasterState;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        main_state: msg.main_state,
        sub_state: msg.sub_state,
        slam_state: msg.slam_state,
        loc_map_id: msg.loc_map_id,
        loc_map_name: msg.loc_map_name.as_str().into(),
        fix_line_intro_state: super::msg::FixLineIntroState::into_rmw_message(std::borrow::Cow::Owned(msg.fix_line_intro_state)).into_owned(),
        pilot_state: super::msg::PilotState::into_rmw_message(std::borrow::Cow::Owned(msg.pilot_state)).into_owned(),
        reserve_info: msg.reserve_info.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      main_state: msg.main_state,
      sub_state: msg.sub_state,
      slam_state: msg.slam_state,
      loc_map_id: msg.loc_map_id,
        loc_map_name: msg.loc_map_name.as_str().into(),
        fix_line_intro_state: super::msg::FixLineIntroState::into_rmw_message(std::borrow::Cow::Borrowed(&msg.fix_line_intro_state)).into_owned(),
        pilot_state: super::msg::PilotState::into_rmw_message(std::borrow::Cow::Borrowed(&msg.pilot_state)).into_owned(),
        reserve_info: msg.reserve_info.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      main_state: msg.main_state,
      sub_state: msg.sub_state,
      slam_state: msg.slam_state,
      loc_map_id: msg.loc_map_id,
      loc_map_name: msg.loc_map_name.to_string(),
      fix_line_intro_state: super::msg::FixLineIntroState::from_rmw_message(msg.fix_line_intro_state),
      pilot_state: super::msg::PilotState::from_rmw_message(msg.pilot_state),
      reserve_info: msg.reserve_info.to_string(),
    }
  }
}


