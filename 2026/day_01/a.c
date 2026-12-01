#include <stdio.h>
#include <stdlib.h>

/** Length of each number on each line of input. */
#define LINE_NUM_LEN (4)

/** Max number possible on any line of input. */
#define MAX_LINE_NUM (999)

int main(void)
{
    int counter[(MAX_LINE_NUM) + 1] = {0};
    int best_a = 0, best_b = 0, best_c = 0;

    FILE *fp = fopen("./input.txt", "r");
    if (fp)
    {
        char buffer[(LINE_NUM_LEN) + 1];
        while (fgets(buffer, sizeof(buffer), fp))
        {
            int line_num = atoi(buffer);
            int temp = ++counter[line_num];
            if (counter[best_a] <= temp)
            {
                if (best_a == line_num)
                {
                    continue;
                }
                best_c = best_b;
                best_b = best_a;
                best_a = line_num;
            }
            else if (counter[best_b] <= temp)
            {
                if (best_b == line_num)
                {
                    continue;
                }
                best_c = best_b;
                best_b = line_num;
            }
            else if (counter[best_c] <= temp)
            {
                best_c = line_num;
            }
        }
        printf("%d\n", (best_a * best_b * best_c));
    }
    else
    {
        printf("input.txt not found!\n");
    }
    return 0;
}
