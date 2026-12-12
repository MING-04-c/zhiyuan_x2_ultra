#!/bin/bash
set -e

show_help() {
  echo "Usage: $script_name [options]"
  echo "Options:"
  echo "  -h, --help                   Show this help message and exit"
  echo "  -s                           Clear cache"
}

locate_to_script_dir() {
  cd $(dirname $0)
}

set_environment_variables() {
  current_dir=$(cd $(dirname $0) && pwd)
  install_dir=${current_dir}/../
  ld_path="${install_dir}/lib:${install_dir}/mc3th/lib"
  export LOG_PATH=${LOG_PATH:-"./log"}
  export EM_APP_NAME=${EM_APP_NAME:-"mc"}
  export LD_LIBRARY_PATH=${ld_path}:$LD_LIBRARY_PATH

  export SUB_NO_SCHEDULER=true
  export AGIBOT_ENABLE_HDS_COMPONENT=false
  export AGIBOT_ENABLE_EVENT_COMPONENT=true
  export AGIBOT_ENABLE_MONITOR_COMPONENT=false
  export AGIBOT_ENABLE_MONITOR=true
  export AGIBOT_ENABLE_AUDIT_COMPONENT=true
  export AIMRT_PLUGIN_SHM_DEFAULT_WAIT_TIME_US=300
  export TIME_WHEEL_SHOW_WARN=true

  export AIMRTE_THREAD_SETTING_SHM_dog=""
  export AIMRTE_THREAD_SETTING_RTPSevent="[5,6]|SCHED_FIFO:85"
  export AIMRTE_THREAD_SETTING_UDPanydm=""
  export AIMRTE_THREAD_SETTING_UDPanyd=""
  export AIMRTE_THREAD_SETTING_SHM="[5,6]|SCHED_RR:85"
  export AIMRTE_THREAD_SETTING_UDPany="[5,6]|SCHED_RR:85"
  export AIMRTE_THREAD_SETTING_UDPunknown="${AIMRTE_THREAD_SETTING_UDPany}"
  export AIMRTE_THREAD_SETTING_UDPdevelop0="${AIMRTE_THREAD_SETTING_UDPany}"
  export AIMRTE_THREAD_SETTING_UDPdevelop0d="${AIMRTE_THREAD_SETTING_UDPany}"
  export AIMRTE_THREAD_SETTING_RTPSflow_control=""
  export MALLOC_CHECK_=3
  export MALLOC_PERTURB_=165
}

initialize_variables() {
  robot_name=""
  env_type=""
  base_path=""
  clear_cache=false
  robot_name_cache_file=""
  mc_config_file=""
}

detect_environment() {
  if [ -n "${AGIBOT_SOFTWARE_HOME}" ]; then
    env_type="REAL"
    mc_config_file="mc.yaml"

    if [ -d "${AGIBOT_SOFTWARE_HOME}/mc_param/robot" ]; then
      # real 目录
      base_path="${AGIBOT_SOFTWARE_HOME}/mc_param/robot"
    elif [ -d "${AGIBOT_SOFTWARE_HOME}/mc_param/src/robot" ]; then
      # sim 模拟 real 目录
      base_path="${AGIBOT_SOFTWARE_HOME}/mc_param/src/robot"
    fi

  else
    env_type="SIM"
    mc_config_file="mc_sim.yaml"
    base_path="${current_dir}/mc_param/src/robot"
    robot_name_cache_file="${current_dir}/sim_robot_name_cache.txt"
  fi
  echo "[${env_type}] Environment detected."
  echo "[${env_type}] Base path: ${base_path}"
  echo "[${env_type}] MC config file: ${mc_config_file}"
}

clear_cache_if_needed() {
  if ${clear_cache}; then
    rm -f "${robot_name_cache_file}"
  fi
}

load_robot_name_from_cache() {
  if [ -f "${robot_name_cache_file}" ]; then
    cached_robot_name=$(cat "${robot_name_cache_file}")
  fi

  if [ -z "${cached_robot_name}" ] || [ ! -f "${base_path}/${cached_robot_name}/${mc_config_file}" ]; then
    if ${clear_cache}; then
      echo "[INFO] No cached robot name (cache was cleared). Entering interactive selection."
    else
      echo "[INFO] No cached robot name. Entering interactive selection."
    fi
    return
  fi

  robot_name="${cached_robot_name}"
}

handle_real_mode() {
  if [ -z "${AGIBOT_PROJECT_ID}" ]; then
    echo "[ERROR] Could not find robot project id."
    exit 1
  fi

  if [ -z "${AGIBOT_HARDWARE_VERSION}" ]; then
    echo "[ERROR] Could not find robot hardware version."
    exit 1
  fi

  robot_name="${AGIBOT_PROJECT_ID}_${AGIBOT_HARDWARE_VERSION}"
}

# 交互式选择 robot_name
handle_sim_mode() {
  parse_arguments "$@"
  clear_cache_if_needed
  load_robot_name_from_cache
  select_robot_name_in_sim_mode
}

process_by_mode() {
  case "${env_type}" in
    "REAL")
      handle_real_mode
      ;;
    "SIM")
      handle_sim_mode "$@"
      ;;
    *)
      echo "[ERROR] Unknown environment type: ${env_type}"
      exit 1
      ;;
  esac
}

select_robot_name_in_sim_mode() {
  if [ -z "${robot_name}" ]; then
    directories=($(find "${base_path}" -maxdepth 1 -mindepth 1 -type d | sort))
    local default_choice=$((${#directories[@]} - 1))
    echo "[${env_type}] Please select a robot in ${base_path}: "

    for i in "${!directories[@]}"; do
      dir_name=$(basename "${directories[${i}]}")
      if [ "$dir_name" = x2_urdf_v1.4 ]; then
        default_choice=$i
      fi
      echo -e "\e[1;31m$i\e[0m: \e[1;32m$dir_name\e[0m"
    done

    read -p "Please enter your choice (default: ${default_choice}): " choice
    choice=${choice:-${default_choice}}
    if [[ "${choice}" =~ ^[0-9]+$ && "${choice}" -ge 0 && "${choice}" -lt "${#directories[@]}" ]]; then
      robot_name=$(basename "${directories[${choice}]}")
      echo "${robot_name}" > "${robot_name_cache_file}"
      echo -e "Selected robot: \e[1;32m${robot_name}\e[0m"
    else
      echo "Invalid choice. Exiting."
      exit 1
    fi
  fi
}

# 解析命令行参数
parse_arguments() {
  while getopts "hs-:" opt; do
    case $opt in
    h)
      show_help
      exit 0
      ;;
    s)
      clear_cache=true
      ;;
    -)
      case "${OPTARG}" in
      help)
        show_help
        exit 0
        ;;
      *)
        echo "Invalid option: --$OPTARG" >&2
        exit 1
        ;;
      esac
      ;;
    \?)
      echo "Invalid option: -$OPTARG" >&2
      exit 1
      ;;
    esac
  done
}

start_mc_app() {
  config_file_path="${base_path}/${robot_name}/${mc_config_file}"
  if [ ! -f "${config_file_path}" ]; then
    echo "[ERROR] Config file could not find: ${config_file_path}"
    exit 1
  fi

  export MC_ENV_PATH="${base_path}"
  
  echo "[${env_type}] Config file path: ${config_file_path}"
  echo "[${env_type}] MC_ENV_PATH: ${MC_ENV_PATH}"
  ./aima-mc-app-main --cfg_file_path="${config_file_path}"
}

main() {
  locate_to_script_dir
  set_environment_variables
  initialize_variables
  detect_environment
  process_by_mode "$@"
  start_mc_app
}

# call main function
main "$@"
