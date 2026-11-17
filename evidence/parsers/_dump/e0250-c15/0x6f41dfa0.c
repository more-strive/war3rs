
int FUN_6f41dfa0(undefined4 param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4)

{
  int iVar1;
  int *in_ECX;
  
  iVar1 = (**(code **)(*in_ECX + 0x300))(param_1,param_3,param_4);
  if (iVar1 == 0) {
    iVar1 = (**(code **)(*in_ECX + 0x268))(0);
    iVar1 = (-(uint)(iVar1 != 0) & 0xffffff48) + 0xb8;
  }
  return iVar1;
}

