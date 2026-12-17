// Frame stream: point count, elapsed seconds, sensor origin, then XYZ points.
// XY is in the reference map, Z is signed height above the fitted floor.
#include <octomap/OcTree.h>
#include <algorithm>
#include <cstdint>
#include <iostream>
#include <vector>

struct Voxel {
  uint32_t hits[3]{}, misses[3]{};
  float first = 0, last = 0;
};

int main(int argc, char** argv) {
  if (argc != 10) return 1;
  const int x0 = std::stoi(argv[1]), y0 = std::stoi(argv[2]);
  const int w = std::stoi(argv[3]), h = std::stoi(argv[4]);
  const double low = std::stod(argv[5]), high = std::stod(argv[6]);
  const int frames = std::stoi(argv[7]);
  const double duration = std::stod(argv[8]);
  const int layers = std::stoi(argv[9]);
  const int64_t size = int64_t(w) * h * layers;
  if (w <= 0 || h <= 0 || layers <= 0 || size > 30000000 || duration <= 0) return 2;
  std::vector<Voxel> data(size);
  std::vector<int> seen(size, 0);
  octomap::OcTree tree(.05);
  octomap::KeyRay ray;
  auto index = [&](const octomap::OcTreeKey& key) {
    const int x = int(key[0])-32768-x0, y = int(key[1])-32768-y0;
    const int z = int(key[2])-32768;
    if (x<0 || x>=w || y<0 || y>=h || z<0 || z>=layers) return -1;
    return ((h-1-y)*w+x)*layers+z;
  };
  for (int frame=1; frame<=frames; ++frame) {
    uint32_t count;
    float elapsed;
    if (!std::cin.read(reinterpret_cast<char*>(&count), 4) || count > 10000000) return 3;
    if (!std::cin.read(reinterpret_cast<char*>(&elapsed), 4)) return 4;
    const int period = std::clamp(int(3*elapsed/duration), 0, 2);
    std::vector<float> xyz(3ULL*(count+1));
    if (!std::cin.read(reinterpret_cast<char*>(xyz.data()), xyz.size()*4)) return 5;
    const octomap::point3d origin(xyz[0],xyz[1],xyz[2]);
    for (size_t j=3; j<xyz.size(); j+=3) {
      const octomap::point3d p(xyz[j],xyz[j+1],xyz[j+2]);
      if (p.z() < -.25 || p.z() > high) continue;
      if (!tree.computeRayKeys(origin,p,ray)) continue;
      // One observation per voxel per frame. A return overrides a traversal.
      for (const auto& key : ray) {
        const int i = index(key);
        if (i<0 || std::abs(seen[i])==frame || tree.keyToCoord(key[2])<low) continue;
        seen[i] = -frame;
        ++data[i].misses[period];
      }
      if (p.z()<low) continue;
      const int i = index(tree.coordToKey(p));
      if (i<0 || seen[i]==frame) continue;
      Voxel& v = data[i];
      if (seen[i]==-frame) --v.misses[period];
      seen[i] = frame;
      if (v.hits[0]+v.hits[1]+v.hits[2]==0) v.first=elapsed;
      v.last=elapsed;
      ++v.hits[period];
    }
  }
  static_assert(sizeof(Voxel)==32);
  std::cout.write(reinterpret_cast<const char*>(data.data()),size*sizeof(Voxel));
  return std::cout ? 0 : 6;
}
