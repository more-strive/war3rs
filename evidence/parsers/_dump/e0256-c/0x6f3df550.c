
int FUN_6f3df550(int param_1,undefined4 param_2)

{
  int *piVar1;
  undefined4 uVar2;
  int iVar3;
  int *in_ECX;
  
  if ((param_1 != 0xd0008) && (param_1 != 0xd000a)) {
    return 2;
  }
  piVar1 = (int *)in_ECX[0xc];
  if (piVar1 == (int *)0x0) {
    piVar1 = (int *)FUN_6f038ae0();
  }
  uVar2 = (**(code **)(*piVar1 + 0xec))(param_2);
  iVar3 = FUN_6f1cce70(uVar2,param_2);
  if (iVar3 == 0) {
    return 0xdd;
  }
  iVar3 = (**(code **)(*in_ECX + 0x324))();
  return (-(uint)(iVar3 != 0) & 0xfffffffe) + 2;
}

