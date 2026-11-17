
undefined4 FUN_6f3683f0(int param_1)

{
  undefined4 uVar1;
  int iVar2;
  int in_ECX;
  undefined4 local_c;
  undefined4 local_8;
  
  local_c = *(undefined4 *)(param_1 + 0x24);
  local_8 = *(undefined4 *)(param_1 + 0x28);
  uVar1 = FUN_6f0bd460(&local_c);
  if ((*(int *)(in_ECX + 0x1c4) != 0) || (0.12 <= *(float *)(in_ECX + 0x390))) {
    uVar1 = FUN_6f36ec40(*(undefined4 *)(param_1 + 0x24),*(undefined4 *)(param_1 + 0x28));
  }
  iVar2 = FUN_6f0a22b0(param_1);
  if (iVar2 != 0) {
    uVar1 = 1;
  }
  return uVar1;
}

