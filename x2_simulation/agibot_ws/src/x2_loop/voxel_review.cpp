// Reads the same world-coordinate frame stream as rays.cpp.
// Output is a bottom-up grid, clipped to the reference map.
#include <octomap/OcTree.h>
#include <algorithm>
#include <cstdint>
#include <iostream>
#include <unordered_map>
#include <vector>

struct Evidence { unsigned hits = 0, misses = 0; };
int main(int argc, char** argv) {
  if (argc != 9) return 1;
  const int x0 = std::stoi(argv[1]), y0 = std::stoi(argv[2]);
  const int w = std::stoi(argv[3]), h = std::stoi(argv[4]);
  const double low = std::stod(argv[5]), high = std::stod(argv[6]);
  const double range = std::stod(argv[7]);
  const int frames = std::stoi(argv[8]);
  if (w <= 0 || h <= 0 || int64_t(w)*h > 64000000) return 2;
  octomap::OcTree tree(.05);
  std::unordered_map<octomap::OcTreeKey, Evidence, octomap::OcTreeKey::KeyHash> votes;
  for (int i = 0; i < frames; ++i) {
    uint32_t count;
    if (!std::cin.read(reinterpret_cast<char*>(&count), 4) || count > 10000000) return 3;
    std::vector<float> xyz(3ULL*(count+1));
    if (!std::cin.read(reinterpret_cast<char*>(xyz.data()), xyz.size()*4)) return 4;
    const octomap::point3d origin(xyz[0],xyz[1],xyz[2]);
    octomap::Pointcloud scan;
    for (size_t j=3; j<xyz.size(); j+=3) {
      octomap::point3d p(xyz[j],xyz[j+1],xyz[j+2]);
      if (p.z() >= low-.65 && p.z() <= high && (range < 0 || (p-origin).norm() <= range))
        scan.push_back(p);
    }
    octomap::KeySet free, occupied;
    // OctoMap deduplicates each scan and gives endpoints priority over misses.
    tree.computeUpdate(scan, origin, free, occupied, -1.);
    for (const auto& k : free) {
      tree.updateNode(k, false, true);
      ++votes[k].misses;
    }
    for (const auto& k : occupied) {
      tree.updateNode(k, true, true);
      ++votes[k].hits;
    }
  }
  tree.updateInnerOccupancy();
  std::vector<uint8_t> pixels(w*h,205), hit(w*h), clear(w*h);
  for (const auto& [k,v] : votes) {
    const int x=int(k[0])-32768-x0, y=int(k[1])-32768-y0;
    const double z=tree.keyToCoord(k[2]);
    if (x<0 || x>=w || y<0 || y>=h || z<low || z>high) continue;
    const int idx=y*w+x;
    if (v.hits) hit[idx]=1;
    if (v.misses>=3) clear[idx]=1;
    if (v.hits>=2 && tree.isNodeOccupied(tree.search(k))) pixels[idx]=0;
  }
  for (int i=0; i<w*h; ++i)
    if (!hit[i] && clear[i]) pixels[i]=254;
  std::cout.write(reinterpret_cast<const char*>(pixels.data()), pixels.size());
  return std::cout ? 0 : 5;
}
