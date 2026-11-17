
int FUN_6f41dfe0(undefined4 param_1)

{
  int iVar1;
  int *in_ECX;
  
  iVar1 = (**(code **)(*in_ECX + 0x304))(param_1);
  if (iVar1 == 0) {
    iVar1 = (**(code **)(*in_ECX + 0x268))(0);
    iVar1 = (-(uint)(iVar1 != 0) & 0xffffff48) + 0xb8;
  }
  return iVar1;
}

