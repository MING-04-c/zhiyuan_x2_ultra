cmake_minimum_required(VERSION 3.8)
project(sim_navigation)

find_package(ament_cmake REQUIRED)

install(DIRECTORY launch rviz DESTINATION share/${PROJECT_NAME})
install(PROGRAMS scripts/sim_bridge.py scripts/sim_cameras.py DESTINATION lib/${PROJECT_NAME})
install(FILES scripts/sim_model.py DESTINATION lib/${PROJECT_NAME})

ament_package()
