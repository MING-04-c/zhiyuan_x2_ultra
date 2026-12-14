FROM ros:humble-ros-base-jammy

ENV RMW_IMPLEMENTATION=rmw_fastrtps_cpp

RUN apt-get update \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
        build-essential \
        ca-certificates \
        cmake \
        curl \
        libassimp5 \
        libcurl4-openssl-dev \
        libeigen3-dev \
        libgflags-dev \
        libgl1-mesa-dri \
        libglfw3 \
        libglx-mesa0 \
        libncurses-dev \
        liboctomap1.9 \
        liborocos-kdl1.5 \
        libpcl-common1.12 \
        libscrypt0 \
        libyaml-cpp-dev \
        mesa-utils \
        pkg-config \
        procps \
        python3-colcon-common-extensions \
        python3-pip \
        ros-humble-grid-map-ros \
        ros-humble-joy \
    && rm -rf /var/lib/apt/lists/*

# The shipped MC binary links against Jammy's Boost.Filesystem ABI.
RUN apt-get update \
    && apt-get install -y --no-install-recommends libboost-filesystem1.74.0 \
    && rm -rf /var/lib/apt/lists/*

# docker exec starts a shell without running the base image's ROS entrypoint.
RUN mkdir -p /agibot/data/var \
    && printf '\n%s\n' \
        'source /opt/ros/humble/setup.bash' \
        'if [ -f /workspace/aimdk/install/local_setup.bash ]; then' \
        '    source /workspace/aimdk/install/local_setup.bash' \
        'fi' >> /root/.bashrc

RUN apt-get update \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
        libpcl-dev \
        python3-opencv \
        python3-yaml \
        ros-humble-navigation2 \
        ros-humble-octomap-server \
        ros-humble-pcl-conversions \
        ros-humble-rviz2 \
    && rm -rf /var/lib/apt/lists/*

RUN python3 -m pip install --no-cache-dir 'numpy<2' 'mujoco==3.3.7' 'open3d-cpu==0.19.0'

WORKDIR /workspace
CMD ["bash"]
