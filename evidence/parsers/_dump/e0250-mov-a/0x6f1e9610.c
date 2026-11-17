
void FUN_6f1e9610(undefined4 param_1,undefined4 param_2)

{
  int iVar1;
  undefined4 local_c;
  undefined4 local_8;
  
  iVar1 = FUN_6f1d0010();
  if (iVar1 == 0) {
    return;
  }
  local_8 = *(undefined4 *)(iVar1 + 0x28);
  local_c = *(undefined4 *)(iVar1 + 0x24);
  FUN_6f1e9470(param_1,param_2,&local_c,&local_8);
  return;
}

