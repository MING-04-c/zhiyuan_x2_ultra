// Input: repeated [uint32 count, float32 origin[3], float32 world_xyz[count][3]].
// Output: int32 lower-left cell, dimensions, then a bottom-up trinary grid.
#include <octomap/OcTree.h>
#include <algorithm>
#include <cstdint>
#include <iostream>
#include <unordered_map>
#include <vector>

struct Votes {
  unsigned last_ray = 0, last_hit = 0, rays = 0, hits = 0;
};

static uint32_t column(const octomap::OcTreeKey& k) {
  return (uint32_t(k[0]) << 16) | k[1];
}

int main(int argc, char** argv) {
  if (argc != 4) return 1;
  const double low = std::stod(argv[1]), high = std::stod(argv[2]), range = std::stod(argv[3]);
  octomap::OcTree tree(0.05);
  octomap::KeyRay ray;
  std::unordered_map<uint32_t, Votes> cells;
  unsigned frame = 0;
  uint32_t count;
  while (std::cin.read(reinterpret_cast<char*>(&count), sizeof(count))) {
    ++frame;
    std::vector<float> xyz(3ULL * (count + 1ULL));
    if (!std::cin.read(reinterpret_cast<char*>(xyz.data()), xyz.size() * sizeof(float))) return 2;
    const octomap::point3d origin(xyz[0], xyz[1], xyz[2]);
    for (size_t i = 3; i < xyz.size(); i += 3) {
      const octomap::point3d end(xyz[i], xyz[i+1], xyz[i+2]);
      // Do not clear a corridor toward distant reflections or ceiling returns.
      if (end.z() > high || end.z() < low - 0.65 || (end-origin).norm() > range) continue;
      if (!tree.computeRayKeys(origin, end, ray)) continue;
      for (const auto& key : ray) {
        const double z = tree.keyToCoord(key[2]);
        if (z < low || z > high) continue;
        auto& v = cells[column(key)];
        if (v.last_ray != frame) {
          v.last_ray = frame;
          ++v.rays;
        }
      }
      if (end.z() >= low) {
        auto& v = cells[column(tree.coordToKey(end))];
        if (v.last_hit != frame) {
          v.last_hit = frame;
          ++v.hits;
        }
      }
    }
  }
  if (!std::cin.eof() || cells.empty()) return 3;
  int xmin = 65535, xmax = 0, ymin = 65535, ymax = 0;
  for (const auto& item : cells) {
    int x = item.first >> 16, y = item.first & 65535;
    xmin = std::min(xmin,x);
    xmax = std::max(xmax,x);
    ymin = std::min(ymin,y);
    ymax = std::max(ymax,y);
  }
  int w = xmax-xmin+1, h = ymax-ymin+1;
  if (int64_t(w)*h > 64000000) return 4;
  std::vector<uint8_t> pixels(w*h,205);
  for (const auto& [key,v] : cells) {
    const int x = (key >> 16)-xmin, y = (key & 65535)-ymin;
    if (v.hits >= 2) pixels[y*w+x] = 0;
    else if (!v.hits && v.rays >= 3) pixels[y*w+x] = 254;
  }
  const int32_t header[] = {xmin-32768, ymin-32768, w, h};
  std::cout.write(reinterpret_cast<const char*>(header), sizeof(header));
  std::cout.write(reinterpret_cast<const char*>(pixels.data()), pixels.size());
  return std::cout ? 0 : 5;
}
