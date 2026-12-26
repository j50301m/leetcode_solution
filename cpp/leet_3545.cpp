#include <vector>

using namespace std;

class Solution {
public:
    int minDeletion(string s, int k) {
        vector<int> appeared(26, 0);
        for (auto c : s) {
            int idx = c - 'a';
            appeared[idx] += 1;
        }

        sort(appeared.begin(), appeared.end());
        int count = 0;
        for (int i = 0; i < appeared.size() - k; i++) {
            count += appeared[i];
        }

        return count;
    }
};