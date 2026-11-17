
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_6f02eef0(void)

{
  float *pfVar1;
  float *in_ECX;
  float local_8;
  
  if (*(int *)(DAT_6fbb82bc + 0x3c) == 0) {
    local_8 = *in_ECX;
    if (_DAT_6fbb82d4 < local_8) {
      do {
        FUN_6f0325c0(&DAT_6fbb82d4);
        FUN_6f032600(&DAT_6fbb82d4);
        FUN_6f0325e0(&DAT_6fbb82d4);
        pfVar1 = (float *)FUN_6f0528b0(&DAT_6fbb82d4);
        local_8 = *pfVar1;
      } while (_DAT_6fbb82d4 < local_8);
    }
    if (DAT_6fbb81d4 <= local_8) {
      FUN_6f0325c0(&local_8);
      FUN_6f032600(&local_8);
      FUN_6f0325e0(&local_8);
    }
  }
  return;
}

