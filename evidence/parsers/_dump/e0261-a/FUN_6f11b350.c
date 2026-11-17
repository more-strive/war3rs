
void FUN_6f11b350(undefined4 param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4)

{
  int iVar1;
  int in_ECX;
  undefined4 local_18;
  undefined4 local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f8b8d68;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  iVar1 = *(int *)(in_ECX + 0x98);
  if (iVar1 != 0) {
    *(int *)(iVar1 + 0x40) = *(int *)(iVar1 + 0x40) + 1;
  }
  local_14 = *(undefined4 *)(*(int *)(in_ECX + 0xa8) + 0x9c);
  local_18 = *(undefined4 *)(in_ECX + 0x90);
  local_8 = 0;
  FUN_6f11b410(&local_18,&local_14,(*(uint *)(*(int *)(in_ECX + 0xa8) + 0x88) >> 0x1e) * 2,param_2,
               param_3,param_4,0,0,2,0);
  if (iVar1 != 0) {
    *(int *)(iVar1 + 0x40) = *(int *)(iVar1 + 0x40) + -1;
  }
  ExceptionList = local_10;
  return;
}

