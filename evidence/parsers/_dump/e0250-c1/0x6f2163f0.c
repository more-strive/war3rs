
undefined4 FUN_6f2163f0(int *param_1,undefined4 *param_2)

{
  undefined4 uVar1;
  undefined4 uVar2;
  int iVar3;
  
  uVar2 = (**(code **)(*param_1 + 100))();
  uVar1 = param_2[7];
  iVar3 = FUN_6f680540(*param_2,uVar2,uVar1);
  if (iVar3 == 0) {
    param_2[10] = 1;
    FUN_6f673200(uVar1);
    FUN_6f2161b0();
  }
  return 1;
}

