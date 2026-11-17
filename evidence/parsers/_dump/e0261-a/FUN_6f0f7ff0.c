
void FUN_6f0f7ff0(int *param_1,undefined4 *param_2)

{
  byte bVar1;
  undefined4 uVar2;
  
  bVar1 = FUN_6f0f5460(*param_1,param_1[1],1,3);
  if ((bVar1 & 0x83) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + -1,param_1[1] + -1);
  }
  else {
    uVar2 = 0xffffffff;
  }
  *param_2 = uVar2;
  if ((bVar1 & 2) == 0) {
    uVar2 = FUN_6f0f4250(*param_1,param_1[1] + -1);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[1] = uVar2;
  if ((bVar1 & 0xe) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + 1,param_1[1] + -1);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[2] = uVar2;
  if ((char)bVar1 < '\0') {
    uVar2 = 0xffffffff;
  }
  else {
    uVar2 = FUN_6f0f4250(*param_1 + -1,param_1[1]);
  }
  param_2[3] = uVar2;
  if ((bVar1 & 8) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + 1,param_1[1]);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[4] = uVar2;
  if ((bVar1 & 0xe0) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + -1,param_1[1] + 1);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[5] = uVar2;
  if ((bVar1 & 0x20) == 0) {
    uVar2 = FUN_6f0f4250(*param_1,param_1[1] + 1);
  }
  else {
    uVar2 = 0xffffffff;
  }
  param_2[6] = uVar2;
  if ((bVar1 & 0x38) == 0) {
    uVar2 = FUN_6f0f4250(*param_1 + 1,param_1[1] + 1);
    param_2[7] = uVar2;
    return;
  }
  param_2[7] = 0xffffffff;
  return;
}

