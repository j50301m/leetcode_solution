#include <vector>

using namespace std;

class Solution {
public:
    vector<int> toggleLightBulbs(vector<int> &bulbs) {
        vector<int> states(101, 0);
        for (int idx : bulbs) {
            states[idx] = (states[idx + 1] + 1) % 2;
        }
        vector<int> ans{};
        for (int i = 0; i < states.size(); i++) {
            if (states[i] == 1) {
                ans.push_back(i);
            }
        }
        return ans;
    }
};