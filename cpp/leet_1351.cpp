#include <vector>

using namespace std;

class Solution {
public:
    int countNegatives(vector<vector<int>> &grid) {

        int total_count = 0;
        for (int i = 0; i < grid.size(); i++) {
            int left = 0;
            int right = grid[i].size();

            while (left < right) {
                int mid = left + (right - left) / 2;

                if (grid[i][mid] > -1) {
                    left = mid + 1;
                } else {
                    right = mid;
                }
            }

            total_count += (grid[i].size() - left);
        }

        return total_count;
    }
};

int main() {}