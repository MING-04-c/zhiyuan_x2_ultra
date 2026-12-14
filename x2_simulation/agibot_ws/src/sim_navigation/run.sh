#!/usr/bin/env bash
set -e

package_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
nav_workspace=$(cd -- "$package_dir/../.." && pwd)
project=$(dirname -- "$nav_workspace")

usage() {
    printf '%s\n' \
        "Usage: $0 sim {build|sensors|mapping|save-map|navigation|drive}" \
        "       $0 course {sensors|cameras|drive}" \
        "       $0 course {mapping|merge-pcd|project|save-map|localize|navigation} [map-directory]" \
        "       $0 real {mapping|navigation} [official launch arguments]"
}

if (( $# < 2 )); then
    usage
    exit 2
fi

mode=$1
action=$2
shift 2
source /opt/ros/humble/setup.bash

case "$mode:$action" in
    real:mapping)
        source "$nav_workspace/install/sim_navigation/local_setup.bash"
        exec ros2 launch spark_fast_lio mapping_agibot.launch.yaml "$@"
        ;;
    real:navigation)
        source "$nav_workspace/install/sim_navigation/local_setup.bash"
        exec ros2 launch my_nav2_pointcloud_pkg nav2_bringup.launch.py "$@"
        ;;
    sim:*|course:*)
        export ROS_LOCALHOST_ONLY=1
        ;;
    *)
        usage
        exit 2
        ;;
esac

map_base="$package_dir/maps/retail"
if [[ "$mode" == course && "$action" != sensors && "$action" != cameras && "$action" != drive ]]; then
    map_dir=$(realpath -m -- "${1:-$nav_workspace/maps/retail-course}")
    if (( $# )); then
        shift
    fi
    map_base="$map_dir/projected_map"
    pcd="$map_dir/map_merged.pcd"
fi

case "$action" in
    build)
        if [[ "$mode" != sim ]]; then
            usage
            exit 2
        fi
        cd "$nav_workspace"
        CMAKE_BUILD_PARALLEL_LEVEL=${CMAKE_BUILD_PARALLEL_LEVEL:-2} \
            colcon --log-base log/sim_navigation build --executor sequential \
            --build-base build/sim_navigation --install-base install/sim_navigation \
            --base-paths src/spark-fast-lio/spark_fast_lio src/my_nav2_pointcloud_pkg \
                src/lidar_localization_ros2 src/ndt_omp_ros2 src/sim_navigation \
            --packages-up-to sim_navigation \
            --cmake-args -DBUILD_TESTING=OFF
        exit
        ;;
    sensors|cameras)
        source "$project/aimdk/install/local_setup.bash"
        scene_name=${X2_SCENE:-test1}
        case "$scene_name" in
            test1|realscence1|retail) ;;
            *) echo "Unknown X2_SCENE: $scene_name" >&2; exit 1 ;;
        esac
        scene="$project/sim_mujoco/configuration/robot/x2_urdf_v1.4/scene_${scene_name}.xml"
        if [[ "$action" == cameras ]]; then
            export MUJOCO_GL=${MUJOCO_GL:-egl}
            exec python3 "$package_dir/scripts/sim_cameras.py" --ros-args -p "scene_file:=$scene" "$@"
        fi
        map_tf=true
        if [[ "$mode" == course ]]; then
            map_tf=false
        fi
        exec python3 "$package_dir/scripts/sim_bridge.py" --ros-args \
            -p "scene_file:=$scene" -p "publish_map_odom:=$map_tf" "$@"
        ;;
    merge-pcd)
        if [[ "$mode" != course ]]; then
            usage
            exit 2
        fi
        exec python3 "$nav_workspace/merge_pcd.py" "$map_dir" "$@"
        ;;
    save-map)
        if [[ "$mode" == course ]]; then
            if [[ ! -s "$pcd" ]]; then
                printf 'Map missing: %s\nRun course merge-pcd and start course project first.\n' "$pcd" >&2
                exit 1
            fi
        else
            map_base=${1:-$map_base}
            mkdir -p -- "$(dirname -- "$map_base")"
        fi
        exec ros2 run nav2_map_server map_saver_cli -f "$map_base" \
            --ros-args -p save_map_timeout:=10.0 -r map:=/projected_map
        ;;
    project|localize)
        if [[ "$mode" != course ]]; then
            usage
            exit 2
        fi
        if [[ ! -s "$pcd" ]]; then
            printf 'Map missing: %s\nRun course merge-pcd first.\n' "$pcd" >&2
            exit 1
        fi
        source "$nav_workspace/install/sim_navigation/local_setup.bash"
        if [[ "$action" == project ]]; then
            exec ros2 launch sim_navigation course_projection.launch.py "pcd:=$pcd" "$@"
        fi
        exec ros2 launch sim_navigation course_localization.launch.py "pcd:=$pcd" "$@"
        ;;
    mapping|navigation|drive)
        source "$nav_workspace/install/sim_navigation/local_setup.bash"
        ;;
    *)
        usage
        exit 2
        ;;
esac

case "$action" in
    mapping)
        if [[ "$mode" == course ]]; then
            mkdir -p -- "$(dirname -- "$map_dir")"
            if ! mkdir -- "$map_dir"; then
                printf 'Choose a new map-directory for this survey.\n' >&2
                exit 1
            fi
            exec ros2 launch sim_navigation sim_mapping.launch.py \
                "save_pcd:=true" "pcd_directory:=$map_dir" "start_rviz:=true" "$@"
        fi
        exec ros2 launch sim_navigation sim_mapping.launch.py "$@"
        ;;
    navigation)
        if [[ "$mode" == course ]]; then
            map_file="${map_base}.yaml"
            launch_args=(min_height:=-0.65 global_inflation_radius:=0.20 allow_unknown:=false
                obstacle_topic:=/x2_sim/obstacle_points "$@")
        else
            map_file=${1:-${map_base}.yaml}
            launch_args=()
        fi
        if [[ ! -f "$map_file" ]]; then
            printf 'Map missing: %s\nUse the %s save-map command first.\n' "$map_file" "$mode" >&2
            exit 1
        fi
        exec ros2 launch sim_navigation sim_navigation.launch.py \
            "map:=$(realpath -- "$map_file")" "${launch_args[@]}"
        ;;
    drive)
        source "$project/aimdk/install/local_setup.bash"
        exec ros2 run my_nav2_pointcloud_pkg cmd_to_aimavel --ros-args \
            -p source_name:=nav2_sim \
            -p max_forward_speed:=0.25 -p min_forward_speed:=0.10 \
            -p max_lateral_speed:=0.25 -p min_lateral_speed:=0.10 \
            -p max_angular_speed:=1.0 -p min_angular_speed:=0.5 \
            -p min_in_place_angular_speed:=0.8
        ;;
esac
