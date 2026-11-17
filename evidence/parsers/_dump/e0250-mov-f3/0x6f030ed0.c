
void FUN_6f030ed0(void)

{
  float *pfVar1;
  float *in_ECX;
  float *pfVar2;
  float *pfVar3;
  float *pfVar4;
  uint local_34;
  uint local_30;
  uint local_2c;
  uint local_28;
  float local_24;
  float local_20;
  float local_1c;
  float local_18;
  uint local_14;
  uint local_10;
  uint local_c;
  uint local_8;
  
  if (in_ECX == (float *)0x0) {
    FUN_6f109ab0(0,0);
    return;
  }
  pfVar1 = in_ECX + 2;
  pfVar3 = in_ECX + 3;
  if (in_ECX[3] < in_ECX[1]) {
    pfVar3 = in_ECX + 1;
  }
  pfVar2 = pfVar1;
  if (*in_ECX < *pfVar1) {
    pfVar2 = in_ECX;
  }
  pfVar4 = in_ECX + 3;
  if (in_ECX[1] < in_ECX[3]) {
    pfVar4 = in_ECX + 1;
  }
  if (*pfVar1 < *in_ECX) {
    pfVar1 = in_ECX;
  }
  local_24 = *pfVar1;
  local_20 = *pfVar4;
  local_1c = *pfVar2;
  local_18 = *pfVar3;
  FUN_6f0528b0(DAT_6fbb82bc + 0x6c);
  local_10 = ~((int)(local_10 + 0xfd000000 ^ local_10) >> 0x1f) & local_10 + 0xfd800000;
  FUN_6f0528b0(DAT_6fbb82bc + 0x70);
  local_c = ~((int)(local_c + 0xfd000000 ^ local_c) >> 0x1f) & local_c + 0xfd800000;
  FUN_6f0528b0(DAT_6fbb82bc + 0x6c);
  local_8 = ~((int)(local_8 + 0xfd000000 ^ local_8) >> 0x1f) & local_8 + 0xfd800000;
  FUN_6f0528b0(DAT_6fbb82bc + 0x70);
  local_34 = ~((int)(local_14 + 0xfd000000 ^ local_14) >> 0x1f) & local_14 + 0xfd800000;
  local_30 = local_8;
  local_2c = local_c;
  local_28 = local_10;
  FUN_6f109b70(&local_34,0);
  return;
}

