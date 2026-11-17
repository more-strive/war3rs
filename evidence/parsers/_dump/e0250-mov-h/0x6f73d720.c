
void FUN_6f73d720(int *param_1,undefined4 param_2)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int in_ECX;
  float local_28;
  float local_24;
  float local_20;
  float local_1c;
  float local_18;
  float local_14;
  float local_10;
  float local_c;
  uint local_8;
  
  local_8 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  iVar1 = param_1[1];
  iVar2 = param_1[2];
  iVar3 = param_1[3];
  *(int *)(in_ECX + 0x80c) = *param_1;
  *(int *)(in_ECX + 0x810) = iVar1;
  *(int *)(in_ECX + 0x814) = iVar2;
  *(int *)(in_ECX + 0x818) = iVar3;
  if (DAT_6fbed448 == 0) {
    FUN_6f771125();
    return;
  }
  local_20 = (*(float *)(in_ECX + 0xd0) - (float)param_1[3] * 128.0) - *(float *)(in_ECX + 0x7f8);
  local_28 = (float)param_1[1] * 128.0 + *(float *)(in_ECX + 200) + *(float *)(in_ECX + 0x7f0);
  local_24 = (float)*param_1 * 128.0 + *(float *)(in_ECX + 0xc4) + *(float *)(in_ECX + 0x7ec);
  local_14 = (*(float *)(in_ECX + 0xcc) - (float)param_1[2] * 128.0) - *(float *)(in_ECX + 0x7f4);
  local_1c = local_24;
  local_18 = local_28;
  local_10 = local_20;
  local_c = local_14;
  FUN_6f73b0a0(&local_28,param_2);
  FUN_6f771125();
  return;
}

