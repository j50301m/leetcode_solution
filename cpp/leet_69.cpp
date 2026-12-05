
class Solution {
public:
    int mySqrt(int x) {
        int left = 0;
        int right = x;
        while (left < right) {
            long long mid = left + (right - left) / 2 + 1;

            if (mid * mid * 1LL > x * 1LL) {
                right = mid - 1;
            } else {
                left = mid;
            }
        }

        return left;
    }
};

int main() {}