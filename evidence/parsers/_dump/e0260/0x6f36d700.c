
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_6f36d700(int param_1,float param_2,undefined4 *param_3)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  int in_ECX;
  undefined4 local_30;
  undefined4 uStack_2c;
  float local_24;
  float local_20;
  undefined4 local_1c;
  undefined4 local_18;
  undefined4 local_14;
  undefined4 local_10;
  undefined4 local_c;
  undefined4 local_8;
  
  FUN_6f34f3a0();
  if (*(int *)(in_ECX + 0x300) != -1) {
    FUN_6f76eff0();
  }
  *(undefined4 *)(in_ECX + 0x300) = 0xffffffff;
  piVar1 = (int *)FUN_6f0ca020(0);
  if (param_1 != 0) {
    local_30 = (undefined4)_DAT_6fbb9e04;
    local_c = local_30;
    uStack_2c = (undefined4)((ulonglong)_DAT_6fbb9e04 >> 0x20);
    local_8 = uStack_2c;
    iVar2 = FUN_6f0bd460(&local_c);
    if (iVar2 != 0) {
      *(undefined4 *)(in_ECX + 0x2fc) = 1;
      (**(code **)(*piVar1 + 0xd0))();
    }
    if (*(int *)(in_ECX + 0x2f8) != 0) {
      FUN_6f04f1a0();
    }
    *(undefined4 *)(in_ECX + 0x2f8) = 0;
    local_18 = 0;
    local_14 = 0;
    local_10 = 0;
    FUN_6f364960(&local_18,0);
    local_24 = param_2 * 0.5;
    local_1c = 0;
    local_20 = local_24;
    uVar3 = FUN_6f76d400(&local_18,&local_24,5);
    *(undefined4 *)(in_ECX + 0x300) = uVar3;
    FUN_6f76f4e0(0);
    *(float *)(in_ECX + 0x304) = local_24;
    *(float *)(in_ECX + 0x308) = local_24 * local_24;
    *(undefined4 *)(in_ECX + 0x30c) = *param_3;
    return;
  }
  (**(code **)(*piVar1 + 0xd4))();
  return;
}

