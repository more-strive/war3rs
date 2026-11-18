
void FUN_6f1b6f70(float *param_1,uint *param_2)

{
  float *pfVar1;
  int in_ECX;
  
  if (0x3727c5ac < (*param_2 & 0x7fffffff)) {
    FUN_6f052af0(param_2);
    FUN_6f052db0();
    if (0x3727c5ac < ((uint)param_2 & 0x7fffffff)) {
      if (*(float *)(in_ECX + 4) <= DAT_6fbb81d4 && DAT_6fbb81d4 != *(float *)(in_ECX + 4)) {
        pfVar1 = (float *)FUN_6f0528b0(&param_2);
        *param_1 = *pfVar1;
        return;
      }
      *param_1 = (float)param_2;
      return;
    }
  }
  *param_1 = DAT_6fbb81d4;
  return;
}

